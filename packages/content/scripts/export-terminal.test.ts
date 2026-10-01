import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import test from "node:test";
import { loadArticles, type LoadedArticle } from "../src/loader.ts";
import { assetsDir } from "../src/paths.ts";
import { terminalContent } from "./export-terminal.ts";

test("terminal export embeds local image bytes and stable UTC dates", () => {
  const article: LoadedArticle = {
    data: {
      title: "Example",
      slug: "example",
      snippet: "Example post",
      category: "Rust",
      pubDate: new Date("2025-01-01T00:00:00Z"),
      readingDuration: 2,
      author: "Luis",
    },
    body: "![portrait](portrait.jpg)",
    file: "example.md",
    draft: false,
    images: { "portrait.jpg": join(assetsDir, "photo.jpg") },
  };
  const content = terminalContent([article]);
  assert.equal(content.articles[0].pubDate, "Wednesday, January 1, 2025");
  assert.equal(content.articles[0].images["portrait.jpg"], "example:portrait.jpg");
  assert.deepEqual(
    Buffer.from(content.images["example:portrait.jpg"], "base64"),
    readFileSync(join(assetsDir, "photo.jpg")),
  );
});

test("the production article loader never exports drafts", () => {
  const content = terminalContent(loadArticles().articles);
  assert.ok(content.articles.every((article) => !article.draft));
  assert.ok(content.images.photo);
});
