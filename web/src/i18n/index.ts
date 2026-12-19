import { createI18n } from 'vue-i18n'
import en from './en'
import ja from './ja'

const messages = { en, ja } satisfies Record<string, typeof en>
export const languages = { en: 'English', ja: '日本語' } satisfies Record<keyof typeof messages, string>
const preference = 'slot.language'

function savedLanguage(): keyof typeof messages {
  const value = localStorage.getItem(preference)
  return value && Object.keys(messages).includes(value) ? value as keyof typeof messages : 'en'
}

export const i18n = createI18n({
  legacy: false,
  globalInjection: true,
  locale: savedLanguage(),
  fallbackLocale: 'en',
  messages,
})

export function applyLanguage(locale: string) {
  document.documentElement.lang = locale
  localStorage.setItem(preference, locale)
}
