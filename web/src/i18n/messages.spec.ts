import { expect, it } from 'vitest'
import en from './en'
import ja from './ja'

type Messages = { [key: string]: string | Messages }

function placeholders(message: string) {
  return [...new Set(message.match(/\{\w+\}/g))].sort()
}

function check(source: Messages, translated: Messages) {
  expect(Object.keys(translated).sort()).toEqual(Object.keys(source).sort())
  for (const [key, english] of Object.entries(source)) {
    const value = translated[key]
    if (typeof english === 'string' && typeof value === 'string') {
      expect(value, key).toBeTruthy()
      expect(placeholders(value), key).toEqual(placeholders(english))
    } else if (typeof english === 'object' && typeof value === 'object') {
      check(english, value)
    } else {
      throw new Error(`Mismatched translation type for ${key}`)
    }
  }
}

it('keeps Japanese messages and substitutions in sync with English', () => {
  check(en, ja)
})
