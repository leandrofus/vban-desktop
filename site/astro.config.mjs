import { copyFile } from 'node:fs/promises'
import { defineConfig } from 'astro/config'
import sitemap from '@astrojs/sitemap'

function sitemapAlias() {
  return {
    name: 'sitemap-alias',
    hooks: {
      'astro:build:done': async ({ dir }) => {
        await copyFile(new URL('sitemap-index.xml', dir), new URL('sitemap.xml', dir))
      },
    },
  }
}

// Served by GitHub Pages at https://leandrofus.github.io/vban-desktop/.
export default defineConfig({
  site: 'https://leandrofus.github.io',
  base: '/vban-desktop',
  i18n: {
    defaultLocale: 'es',
    locales: ['es', 'en', 'ru'],
    routing: { prefixDefaultLocale: false },
  },
  integrations: [
    sitemap({
      i18n: {
        defaultLocale: 'es',
        locales: { es: 'es-ES', en: 'en-US', ru: 'ru-RU' },
      },
    }),
    sitemapAlias(),
  ],
})
