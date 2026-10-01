import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { contact, experiences, formatDate, profile, projects } from "../src/index.ts";
import { loadArticles, type LoadedArticle } from "../src/loader.ts";
import { assetsDir } from "../src/paths.ts";

export function terminalContent(articles: LoadedArticle[]) {
  const images: Record<string, string> = {
    photo: readFileSync(join(assetsDir, profile.photo.file)).toString("base64"),
  };
  const embedded = articles.map((article) => {
    const references: Record<string, string> = {};
    for (const [src, path] of Object.entries(article.images)) {
      const id = `${article.data.slug}:${src}`;
      images[id] = readFileSync(path).toString("base64");
      references[src] = id;
    }
    return {
      ...article.data,
      pubDate: formatDate(article.data.pubDate),
      body: article.body,
      draft: article.draft,
      images: references,
    };
  });
  return { profile, projects, experiences, contact, articles: embedded, images };
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const drafts = process.argv.includes("--drafts");
  const { articles, skipped } = loadArticles({ drafts });
  const content = terminalContent(articles);
  const output = fileURLToPath(new URL("../dist/terminal-content.json", import.meta.url));
  mkdirSync(dirname(output), { recursive: true });
  writeFileSync(output, JSON.stringify(content) + "\n");
  console.log(
    `content: ${articles.length} article(s)${drafts ? " including drafts" : ""}, ${Object.keys(content.images).length} image(s)`,
  );
  for (const { file, reason } of skipped) console.log(`content: skipped ${file} (${reason})`);
}
