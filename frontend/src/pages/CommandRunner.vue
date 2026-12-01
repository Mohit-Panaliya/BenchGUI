<template>
  <div class="p-5 space-y-6">
    <PageHeader title="Command Runner" subtitle="Run any bench command" />
    <div class="bg-surface-white rounded-lg shadow p-4">
      <div class="space-y-3">
        <FormControl label="Site (optional)">
          <input v-model="site" class="w-full border rounded px-3 py-2" placeholder="dev.localhost" />
        </FormControl>
        <FormControl label="Arguments (space separated)">
          <input v-model="argsText" class="w-full border rounded px-3 py-2" placeholder="list-apps" />
        </FormControl>
        <Button variant="solid" :loading="running" @click="run">Run</Button>
      </div>
    </div>
    <div class="bg-surface-white rounded-lg shadow p-4"><h3 class="font-medium mb-3">Output</h3>
      <pre class="text-xs whitespace-pre-wrap font-mono max-h-96 overflow-auto">{{ output }}</pre>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import axios from 'axios'
import { Button, Card, FormControl, PageHeader } from 'frappe-ui'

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
