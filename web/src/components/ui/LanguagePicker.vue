<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { languages } from '@/i18n'

const { locale } = useI18n({ useScope: 'global' })
</script>

<template>
  <select
    v-model="locale"
    :aria-label="$t('common.language')"
    class="cursor-pointer rounded-lg bg-background px-2 py-1 text-sm text-foreground focus-visible:ring-2 focus-visible:ring-primary"
  >
    <option v-for="(name, code) in languages" :key="code" :value="code" :lang="code">
      {{ name }}
    </option>
  </select>
</template>
