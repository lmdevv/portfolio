"""Interoperability and security tests against the real Rust server and TUI.

Python/AsyncSSH are development-only clients; neither ships in the release.
"""

import asyncio
import os
from pathlib import Path
import re
import signal
import subprocess
import tempfile
import unittest

import asyncssh

ROOT = Path(__file__).resolve().parents[2]
SERVER = Path(os.environ.get("PORTFOLIO_TEST_SERVER", ROOT / "apps/ssh-server/dist/portfolio-ssh-server-linux-x64"))
CLI = Path(os.environ.get("PORTFOLIO_TEST_CLI", ROOT / "apps/ssh/dist/portfolio-linux-x64"))
FRAME = b"\x1b[?2026l"


class Viewer:
    def __init__(self, connection, process):
        self.connection = connection
        self.process = process
        self.output = bytearray()
        self.ready = asyncio.Event()
        self.reader = asyncio.create_task(self.drain())

    async def drain(self):
        tail = b""
        try:
            while data := await self.process.stdout.read(65536):
                combined = tail + data
                previous = len(tail)
                for match in re.finditer(re.escape(b"\x1b[6n"), combined):
                    if match.end() > previous:
                        self.process.stdin.write(b"\x1b[1;1R")
                for match in re.finditer(re.escape(b"\x1b[5n"), combined):
                    if match.end() > previous:
                        self.process.stdin.write(b"\x1b[6;20;10t\x1b[0n")
                if FRAME in combined:
                    self.ready.set()
                if len(self.output) < 262144:
                    self.output.extend(data[:262144-len(self.output)])
                tail = combined[-32:]
        except (asyncssh.Error, ConnectionError):
            pass

    def text(self):
        text = self.output.decode("utf-8", errors="replace")
        text = re.sub(r"\x1b\][\s\S]*?(?:\x07|\x1b\\)", "", text)
        text = re.sub(r"\x1b[_P][\s\S]*?\x1b\\", "", text)
        return re.sub(r"\x1b\[[0-?]*[ -/]*[@-~]", "", text)

    async def close(self):
        self.process.stdin.write(b"q")
        await asyncio.wait_for(self.process.wait_closed(), 5)
        await self.reader
        self.connection.close()
        await self.connection.wait_closed()


class PublicSSHTests(unittest.IsolatedAsyncioTestCase):
    async def asyncSetUp(self):
        self.directory = tempfile.TemporaryDirectory(prefix="portfolio-ssh-test-")
        self.path = Path(self.directory.name)
        self.connections = []
        self.viewers = []
        self.server = None
        await self.start_server()

    async def start_server(self, sessions=4, seconds=15, setup=3):
        self.log = open(self.path / "server.log", "w")
        self.server = subprocess.Popen([
            str(SERVER), "--bind", "::1", "--port", "0", "--host-key", str(self.path / "host_key"),
            "--generate-host-key", "--binary", str(CLI), "--max-sessions", str(sessions),
            "--session-seconds", str(seconds), "--setup-seconds", str(setup),
        ], stdout=subprocess.DEVNULL, stderr=self.log)
        for _ in range(100):
            text = (self.path / "server.log").read_text()
            match = re.search(r"listening on \[::1\]:(\d+)", text)
            if match:
                self.port = int(match[1])
                return
            if self.server.poll() is not None:
                self.fail(f"server failed to start: {text}")
            await asyncio.sleep(.05)
        self.fail("server did not report its listening address")

    async def stop_server(self):
        if self.server and self.server.poll() is None:
            self.server.send_signal(signal.SIGTERM)
            try:
                await asyncio.to_thread(self.server.wait, timeout=5)
            except subprocess.TimeoutExpired:
                self.server.kill()
                await asyncio.to_thread(self.server.wait)
                self.fail("server failed to stop and reap its children")
        if getattr(self, "log", None):
            self.log.close()

    async def asyncTearDown(self):
        for connection in self.connections:
            connection.close()
        for connection in self.connections:
            await connection.wait_closed()
        for viewer in self.viewers:
            await asyncio.wait_for(viewer.reader, 3)
        await self.stop_server()
        self.directory.cleanup()

    async def connect(self, username="visitor", **options):
        connection = await asyncssh.connect(
            "::1", self.port, username=username, known_hosts=None, client_keys=[], config=None, **options
        )
        self.connections.append(connection)
        return connection

    async def viewer(self, route=None, username="visitor"):
        connection = await self.connect(username)
        process = await connection.create_process(route, term_type="xterm-256color", term_size=(120,40), encoding=None)
        viewer = Viewer(connection, process)
        self.viewers.append(viewer)
        await asyncio.wait_for(viewer.ready.wait(), 5)
        return viewer

    async def test_any_username_receives_only_the_portfolio(self):
        for username in ("visitor", "root"):
            viewer = await self.viewer("/projects", username)
            self.assertIn("Tabby", viewer.text())
            await viewer.close()
            self.assertEqual(viewer.process.exit_status, 0)

    async def test_route_resize_clipboard_and_clean_exit(self):
        viewer = await self.viewer("/contact")
        self.assertIn("luis.mario.agreda@outlook.com", viewer.text())
        viewer.process.change_terminal_size(80,24)
        viewer.process.stdin.write(b"y")
        await asyncio.sleep(.15)
        self.assertIn(b"\x1b]52;c;", viewer.output)
        await viewer.close()
        self.assertEqual(viewer.process.exit_status, 0)

    async def test_route_text_is_literal_and_nonterminals_are_rejected(self):
        for path in ("/projects.html", "/blog/Release notes", "--version", "/blog/café"):
            viewer = await self.viewer(path)
            self.assertIn(f"/{path.lstrip('/')} does not exist.", viewer.text().replace("▀", " "))
            await viewer.close()
            self.assertEqual(viewer.process.exit_status, 0)
        for path in ("/about\n", "a" * 513):
            connection = await self.connect()
            with self.assertRaises(asyncssh.Error):
                await connection.create_process(path, term_type="xterm-256color")
        # A fresh transport because each transport is intentionally one-session-only.
        connection = await self.connect()
        with self.assertRaises(asyncssh.Error):
            await connection.create_process("/blog")

    async def test_ssh_compression_negotiates_zlib_when_requested(self):
        connection = await self.connect(compression_algs=["zlib@openssh.com", "none"])
        self.assertEqual(connection.get_extra_info("recv_compression"), "zlib@openssh.com")
        process = await connection.create_process(
            "/projects", term_type="xterm-256color", term_size=(120, 40), encoding=None
        )
        viewer = Viewer(connection, process)
        self.viewers.append(viewer)
        await asyncio.wait_for(viewer.ready.wait(), 5)
        self.assertIn("Lar Media Service", viewer.text())
        await viewer.close()
        self.assertEqual(process.exit_status, 0)

    async def test_sftp_and_forwarding_are_rejected(self):
        connection = await self.connect()
        with self.assertRaises(asyncssh.Error):
            await connection.start_sftp_client()
        with self.assertRaises(asyncssh.ChannelOpenError):
            await connection.open_connection("127.0.0.1",22)
        with self.assertRaises(asyncssh.ChannelListenError):
            await connection.forward_remote_port("127.0.0.1",0,"127.0.0.1",22)

    async def test_four_session_limit_and_slot_reuse_after_disconnect(self):
        viewers = [await self.viewer() for _ in range(4)]
        connection = await self.connect()
        with self.assertRaises(asyncssh.ChannelOpenError):
            await connection.create_process(term_type="xterm-256color")
        viewers[0].connection.close()
        await viewers[0].connection.wait_closed()
        for _ in range(40):
            try:
                replacement = await self.viewer("/experience")
                break
            except asyncssh.ChannelOpenError:
                await asyncio.sleep(.05)
        else:
            self.fail("disconnected child's slot was not released")
        self.assertIn("Research", replacement.text())

    async def test_second_session_on_same_connection_is_rejected(self):
        viewer = await self.viewer()
        with self.assertRaises(asyncssh.ChannelOpenError):
            await viewer.connection.create_process(term_type="xterm-256color")

    async def test_time_limit_terminates_the_tui(self):
        await self.stop_server()
        await self.start_server(seconds=1)
        viewer = await self.viewer()
        await asyncio.wait_for(viewer.process.wait_closed(),4)
        await viewer.reader
        self.assertIn("Session time limit reached",viewer.text())
        self.assertNotEqual(viewer.process.exit_status,0)

    async def test_abandoned_handshake_is_closed(self):
        await self.stop_server()
        await self.start_server(setup=1)
        reader, writer = await asyncio.open_connection("::1",self.port)
        self.assertTrue((await reader.readline()).startswith(b"SSH-2.0-"))
        self.assertEqual(await asyncio.wait_for(reader.read(),3),b"")
        writer.close()
        await writer.wait_closed()

    async def test_shutdown_reaps_active_tui_children_and_preserves_key(self):
        viewers = [await self.viewer() for _ in range(2)]
        children = subprocess.check_output(["ps","-o","pid=","--ppid",str(self.server.pid)],text=True).split()
        self.assertEqual(len(children),2)
        key = (self.path / "host_key").read_bytes()
        self.assertEqual((self.path / "host_key").stat().st_mode & 0o777,0o600)
        await self.stop_server()
        for viewer in viewers:
            await asyncio.wait_for(viewer.process.wait_closed(),3)
        self.assertTrue(all(not Path(f"/proc/{pid}").exists() for pid in children))
        await self.start_server()
        self.assertEqual((self.path / "host_key").read_bytes(),key)

    async def test_native_health_check_pins_the_existing_key(self):
        result = await asyncio.to_thread(subprocess.run,[str(SERVER),"--check","--bind","::1","--port",str(self.port),"--host-key",str(self.path / "host_key")],capture_output=True,text=True,timeout=20)
        self.assertEqual(result.returncode,0,result.stderr)
        self.assertIn("health check passed",result.stdout)


if __name__ == "__main__":
    unittest.main(verbosity=2)
