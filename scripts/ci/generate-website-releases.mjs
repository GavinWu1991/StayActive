#!/usr/bin/env node
import fs from "node:fs";
import path from "node:path";

const repo = process.env.GITHUB_REPOSITORY || "GavinWu1991/StayActive";
const token = process.env.GITHUB_TOKEN || "";
const outputPath = process.argv[2] || "website/releases.json";
const apiUrl = `https://api.github.com/repos/${repo}/releases?per_page=15`;

const headers = {
  Accept: "application/vnd.github+json",
  "User-Agent": "StayActive-Website-Builder",
};
if (token) {
  headers.Authorization = `Bearer ${token}`;
}

async function main() {
  const response = await fetch(apiUrl, { headers });
  if (!response.ok) {
    throw new Error(`GitHub API responded with ${response.status} ${response.statusText}`);
  }

  const rawReleases = await response.json();
  if (!Array.isArray(rawReleases)) {
    throw new Error("Unexpected response payload from GitHub Releases API");
  }

  const releases = rawReleases
    .filter((rel) => !rel.draft)
    .map((rel) => ({
      tag_name: rel.tag_name || "",
      name: rel.name || rel.tag_name || "StayActive",
      published_at: rel.published_at || rel.created_at || "",
      prerelease: Boolean(rel.prerelease),
      html_url: rel.html_url || `https://github.com/${repo}/releases`,
      body: rel.body || "",
      assets: Array.isArray(rel.assets)
        ? rel.assets
            .filter((asset) => asset && asset.name && asset.browser_download_url)
            .map((asset) => ({
              name: asset.name,
              size: Number(asset.size) || 0,
              download_url: asset.browser_download_url,
              download_count: Number(asset.download_count) || 0,
            }))
        : [],
    }));

  if (releases.length === 0 && fs.existsSync(outputPath)) {
    console.warn("No published releases returned; keeping existing manifest:", outputPath);
    return;
  }

  const manifest = {
    generated_at: new Date().toISOString(),
    repository: repo,
    releases,
  };

  fs.mkdirSync(path.dirname(outputPath), { recursive: true });
  fs.writeFileSync(outputPath, `${JSON.stringify(manifest, null, 2)}\n`, "utf8");
  console.log(`Wrote ${releases.length} release(s) to ${outputPath}`);
}

main().catch((err) => {
  console.warn(`Warning: failed to refresh releases manifest (${err.message})`);
  if (fs.existsSync(outputPath)) {
    console.warn(`Keeping existing ${outputPath} so website deploy can continue.`);
    process.exit(0);
  }
  process.exit(1);
});
