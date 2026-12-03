import type { Lang } from './i18n'

export const REPO_URL = 'https://github.com/leandrofus/vban-desktop'

const base = import.meta.env.BASE_URL.replace(/\/$/, '')

/** The site's home page in a language. */
export function homePath(lang: Lang): string {
  return lang === 'es' ? `${base}/` : `${base}/${lang}/`
}

/** A file served from public/ (favicon, manifest). */
export function assetPath(name: string): string {
  return `${base}/${name}`
}
