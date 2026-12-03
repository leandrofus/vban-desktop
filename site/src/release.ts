// The latest release, read once at build time: the Pages workflow rebuilds
// the site whenever a release is published.
export const REPO = process.env.RELEASE_REPO || 'leandrofus/vban-desktop'

export interface Asset {
  name: string
  url: string
}

export interface Release {
  tag: string
  assets: Asset[]
}

export async function latestRelease(): Promise<Release | null> {
  try {
    const headers: Record<string, string> = { Accept: 'application/vnd.github+json' }
    if (process.env.GITHUB_TOKEN) headers.Authorization = `Bearer ${process.env.GITHUB_TOKEN}`
    const res = await fetch(`https://api.github.com/repos/${REPO}/releases/latest`, { headers })
    if (!res.ok) throw new Error(`HTTP ${res.status}`)
    const rel = await res.json()
    return {
      tag: rel.tag_name,
      assets: rel.assets.map((a: { name: string; browser_download_url: string }) => ({
        name: a.name,
        url: a.browser_download_url,
      })),
    }
  } catch (e) {
    console.warn(`latest release of ${REPO}: ${e}; the page links to the releases list instead`)
    return null
  }
}

export type System = 'apt' | 'dnf' | 'pacman' | 'windows' | 'portable'

export interface InstallPlan {
  lines: string[]
  prompt: '$ ' | 'PS> '
  kind: 'linux-pkg' | 'windows' | 'portable'
  assetName: string
  downloadUrl: string
}

const latestURL = (name: string) => `https://github.com/${REPO}/releases/latest/download/${name}`

/** The commands that download and install a release on a system. */
export function installPlan(rel: Release, sys: System): InstallPlan | null {
  const find = (re: RegExp) => rel.assets.find((a) => re.test(a.name))

  switch (sys) {
    case 'apt': {
      const latest = find(/^vban-desktop_latest_amd64\.deb$/)
      if (latest) {
        const url = latestURL(latest.name)
        return {
          lines: [`curl -fLO ${url}`, `sudo apt install ./${latest.name}`],
          prompt: '$ ',
          kind: 'linux-pkg',
          assetName: latest.name,
          downloadUrl: url,
        }
      }
      const a = find(/_amd64\.deb$/)
      return a
        ? {
            lines: [`curl -fLO ${a.url}`, `sudo apt install ./${a.name}`],
            prompt: '$ ',
            kind: 'linux-pkg',
            assetName: a.name,
            downloadUrl: a.url,
          }
        : null
    }
    case 'dnf': {
      const latest = find(/^vban-desktop-latest\.x86_64\.rpm$/)
      if (latest) {
        const url = latestURL(latest.name)
        return {
          lines: [`curl -fLO ${url}`, `sudo dnf install ./${latest.name}`],
          prompt: '$ ',
          kind: 'linux-pkg',
          assetName: latest.name,
          downloadUrl: url,
        }
      }
      const a = find(/\.x86_64\.rpm$/)
      return a
        ? {
            lines: [`curl -fLO ${a.url}`, `sudo dnf install ./${a.name}`],
            prompt: '$ ',
            kind: 'linux-pkg',
            assetName: a.name,
            downloadUrl: a.url,
          }
        : null
    }
    case 'pacman': {
      const latest = find(/^vban-desktop-latest-x86_64\.pkg\.tar\.zst$/)
      if (latest) {
        const url = latestURL(latest.name)
        return {
          lines: [`curl -fLO ${url}`, `sudo pacman -U ./${latest.name}`],
          prompt: '$ ',
          kind: 'linux-pkg',
          assetName: latest.name,
          downloadUrl: url,
        }
      }
      const a = find(/-x86_64\.pkg\.tar\.zst$/)
      return a
        ? {
            lines: [`curl -fLO ${a.url}`, `sudo pacman -U ./${a.name}`],
            prompt: '$ ',
            kind: 'linux-pkg',
            assetName: a.name,
            downloadUrl: a.url,
          }
        : null
    }
    case 'windows': {
      const latest = find(/^vban-desktop-latest-windows-x86_64-setup\.exe$/)
      if (latest) {
        const url = latestURL(latest.name)
        return {
          lines: [`curl.exe -fLO ${url}`, `Start-Process -Wait .\\${latest.name}`],
          prompt: 'PS> ',
          kind: 'windows',
          assetName: latest.name,
          downloadUrl: url,
        }
      }
      const a = find(/-windows-x86_64-setup\.exe$/)
      return a
        ? {
            lines: [`curl.exe -fLO ${a.url}`, `Start-Process -Wait .\\${a.name}`],
            prompt: 'PS> ',
            kind: 'windows',
            assetName: a.name,
            downloadUrl: a.url,
          }
        : null
    }
    case 'portable': {
      const latest = find(/^vban-desktop-latest-linux-x86_64\.tar\.gz$/)
      if (latest) {
        const url = latestURL(latest.name)
        return {
          lines: [
            `curl -fLO ${url}`,
            `tar -xzf ${latest.name}`,
            `./vban-desktop-*-linux-x86_64/vban-tray`,
          ],
          prompt: '$ ',
          kind: 'portable',
          assetName: latest.name,
          downloadUrl: url,
        }
      }
      const a = find(/-linux-x86_64\.tar\.gz$/)
      if (!a) return null
      const dir = a.name.replace(/\.tar\.gz$/, '')
      return {
        lines: [`curl -fLO ${a.url}`, `tar -xzf ${a.name}`, `./${dir}/vban-tray`],
        prompt: '$ ',
        kind: 'portable',
        assetName: a.name,
        downloadUrl: a.url,
      }
    }
  }
}
