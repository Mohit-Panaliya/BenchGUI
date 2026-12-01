<template>
  <div>
    <div class="sticky top-0 z-10 shrink-0">
      <PageHeader>
        <div class="flex items-center justify-between w-full">
          <div>
            <h1 class="text-base font-semibold text-ink-gray-9">Command Runner</h1>
            <p class="text-xs text-ink-gray-5">Run any bench command</p>
          </div>
        </div>
      </PageHeader>
    </div>

    <div class="p-5 space-y-4">
      <div class="bg-surface-white rounded-lg border border-outline-gray-2 shadow-sm">
        <div class="px-5 py-3 border-b border-outline-gray-2">
          <h3 class="text-sm font-semibold text-ink-gray-9">Run command</h3>
        </div>
        <div class="p-4 space-y-3">
          <FormControl label="Site (optional)" type="text" v-model="site" placeholder="dev.localhost" />
          <FormControl label="Arguments (space separated)" type="text" v-model="argsText" placeholder="list-apps" />
          <Button variant="solid" :loading="running" @click="run">
            <template #prefix><LucidePlay class="h-4 w-4" /></template>
            Run
          </Button>
        </div>
      </div>

      <div v-if="output" class="bg-surface-white rounded-lg border border-outline-gray-2 shadow-sm">
        <div class="px-5 py-3 border-b border-outline-gray-2">
          <h3 class="text-sm font-semibold text-ink-gray-9">Output</h3>
        </div>
        <pre class="p-4 text-xs whitespace-pre-wrap font-mono text-ink-gray-7 max-h-96 overflow-auto">{{ output }}</pre>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import axios from 'axios'
import { Button, FormControl, PageHeader } from 'frappe-ui'
import LucidePlay from '~icons/lucide/play'

const site = ref('')
const argsText = ref('')
const running = ref(false)
const output = ref('')

async function run() {
  running.value = true
  try {
    const args = argsText.value.trim().split(/\s+/).filter(Boolean)
    const { data } = await axios.post('/api/bench/command', { site: site.value || undefined, args })
    output.value = `> ${data.command}\n${data.stdout || ''}${data.stderr ? '\nSTDERR:\n' + data.stderr : ''}`
  } catch (e: any) {
    output.value = e?.response?.data?.stderr || String(e)
  } finally { running.value = false }
}
</script>
