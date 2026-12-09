// Copy a README for a package registry with every relative link made absolute.
//
//   node .github/scripts/readme-links.mjs <source README> <destination>
//
// PyPI (and the other registries that render a copied README) resolve
// relative links against their own pages, where `[SECURITY.md](SECURITY.md)`
// or `bindings/go` lead nowhere. On GitHub they work, so the source keeps them;
// the copy that ships points them at the repository instead: files and folders
// to github.com/<repo>/blob/main/..., images to raw.githubusercontent.com.
// Absolute URLs, `#anchors` and `mailto:` stay as they are.
import { readFileSync, writeFileSync } from 'node:fs'
import { dirname, posix, relative, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const [src, dst] = process.argv.slice(2)
if (!src || !dst) {
  console.error('usage: readme-links.mjs <source> <destination>')
  process.exit(2)
}
const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..')
const repo = process.env.GITHUB_REPOSITORY || process.env.README_REPOSITORY
if (!repo || !/^[\w.-]+\/[\w.-]+$/.test(repo)) {
  console.error('readme-links: GITHUB_REPOSITORY (owner/name) is not set')
  process.exit(2)
}
const ref = process.env.README_REF || 'main'
const base = relative(root, dirname(resolve(src))).split('\\').join('/')

const isRelative = (u) => u && !/^(?:[a-z][a-z0-9+.-]*:|\/\/|#|\/)/i.test(u)
const absolute = (u, image) => {
  const [path, hash = ''] = u.split(/(?=#)/)
  const full = posix.normalize(posix.join(base || '.', path)).replace(/^\.\//, '')
  return image
    ? `https://raw.githubusercontent.com/${repo}/${ref}/${full}${hash}`
    : `https://github.com/${repo}/blob/${ref}/${full}${hash}`
}

let n = 0
const fix = (u, image) => {
  if (!isRelative(u)) return u
  n += 1
  return absolute(u, image)
}

let text = readFileSync(src, 'utf8')
// Code blocks are left alone: a `[x](y)` inside one is not a link.
const parts = text.split(/(^```[\s\S]*?^```)/m)
for (let i = 0; i < parts.length; i += 2) {
  parts[i] = parts[i]
    // ![alt](path "title") and [text](path "title")
    .replace(/(!?)\[((?:[^\]\\]|\\.)*)\]\(\s*<?([^)\s>]+)>?((?:\s+"[^"]*")?)\s*\)/g,
      (m, bang, label, url, title) => `${bang}[${label}](${fix(url, bang === '!')}${title})`)
    // the outer link of a badge, [![alt](img)](path), whose label holds brackets
    .replace(/\]\(\s*<?([^)\s>]+)>?((?:\s+"[^"]*")?)\s*\)/g,
      (m, url, title) => `](${fix(url, /\.(png|jpe?g|gif|svg|webp)$/i.test(url))}${title})`)
    // <img src="..."> and <a href="...">
    .replace(/(<img\b[^>]*?\bsrc=")([^"]+)(")/gi, (m, a, url, b) => a + fix(url, true) + b)
    .replace(/(<a\b[^>]*?\bhref=")([^"]+)(")/gi, (m, a, url, b) => a + fix(url, false) + b)
    // [label]: path   (reference definitions)
    .replace(/^(\s{0,3}\[[^\]]+\]:\s*)(\S+)/gm, (m, a, url) => a + fix(url, /\.(png|jpe?g|gif|svg|webp)$/i.test(url)))
}
text = parts.join('')
writeFileSync(dst, text)
console.log(`readme-links: ${src} -> ${dst}, ${n} relative link(s) made absolute (${repo}@${ref})`)
