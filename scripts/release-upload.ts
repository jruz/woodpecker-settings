import { log } from "./log";
import { Glob } from "bun";

const upload = async (file: string, tag: string): Promise<void> => {
  const token = process.env.CODEBERG_TOKEN;
  if (!token) throw new Error("CODEBERG_TOKEN is not set");

  const repo = process.env.CI_REPO;
  if (!repo) throw new Error("CI_REPO is not set");

  const url = `https://codeberg.org/api/v1/repos/${repo}/releases/tags/${tag}/assets?name=${file}`;
  const body = await Bun.file(file).arrayBuffer();

  const res = await fetch(url, {
    method: "POST",
    headers: {
      Authorization: `token ${token}`,
      "Content-Type": "application/octet-stream",
    },
    body,
  });

  if (!res.ok) {
    const text = await res.text();
    throw new Error(`${res.status} ${text}`);
  }
};

const main = async () => {
  const tag = process.argv[2];
  if (!tag) {
    log.error("usage: bun scripts/release-upload.ts <tag>");
    process.exit(1);
  }

  const glob = new Glob("woodpecker-settings-*");
  const files = Array.from(glob.scanSync("."));

  if (files.length === 0) {
    log.error("no woodpecker-settings-* files found");
    process.exit(1);
  }

  await Promise.all(files.map(async (file) => {
    log.info(`uploading ${file}...`);
    await upload(file, tag);
    log.info(`uploaded ${file}`);
  }));

  log.info("release upload complete");
};

await main();
