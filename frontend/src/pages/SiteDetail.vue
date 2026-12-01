<template>
  <div>
    <div class="sticky top-0 z-10 shrink-0">
      <PageHeader>
        <div class="flex items-center justify-between w-full">
          <div>
            <h1 class="text-base font-semibold text-ink-gray-9">{{ site }}</h1>
            <p class="text-xs text-ink-gray-5">Site details & operations</p>
          </div>
          <Button variant="subtle" size="sm" @click="$router.push('/sites')">
            <template #prefix><LucideArrowLeft class="h-4 w-4" /></template>
            Back
          </Button>
        </div>
      </PageHeader>
    </div>

    <div class="p-5 space-y-4">
      <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
        <div class="bg-surface-white rounded-lg border border-outline-gray-2 shadow-sm">
          <div class="px-5 py-3 border-b border-outline-gray-2">
            <h3 class="text-sm font-semibold text-ink-gray-9">Operations</h3>
          </div>
          <div class="p-4 space-y-2">
            <Button variant="solid" class="w-full" @click="migrate">Migrate</Button>
            <Button variant="subtle" class="w-full" @click="backup">Backup</Button>
            <Button variant="subtle" class="w-full" @click="clearCache">Clear cache</Button>
            <Button variant="subtle" class="w-full" @click="useSite">Set as default site</Button>
          </div>
        </div>
        <div class="bg-surface-white rounded-lg border border-outline-gray-2 shadow-sm">
          <div class="px-5 py-3 border-b border-outline-gray-2">
            <h3 class="text-sm font-semibold text-ink-gray-9">Modes</h3>
          </div>
          <div class="p-4 space-y-3">
            <div class="flex items-center justify-between">
              <span class="text-sm text-ink-gray-7">Maintenance mode</span>
              <Button size="sm" @click="toggleMaintenance">{{ maintenance ? 'Turn OFF' : 'Turn ON' }}</Button>
            </div>
            <div class="flex items-center justify-between">
              <span class="text-sm text-ink-gray-7">Developer mode</span>
              <Button size="sm" @click="toggleDevMode">{{ devMode ? 'Turn OFF' : 'Turn ON' }}</Button>
            </div>
          </div>
        </div>
      </div>

      <div class="bg-surface-white rounded-lg border border-outline-gray-2 shadow-sm">
        <div class="px-5 py-3 border-b border-outline-gray-2 flex items-center justify-between">
          <h3 class="text-sm font-semibold text-ink-gray-9">Installed apps</h3>
          <Button size="sm" variant="subtle" @click="loadApps">Refresh</Button>
        </div>
        <pre class="p-4 text-xs whitespace-pre-wrap font-mono text-ink-gray-7 max-h-64 overflow-auto">{{ appsOutput }}</pre>
      </div>

      <div class="bg-surface-white rounded-lg border border-outline-gray-2 shadow-sm">
        <div class="px-5 py-3 border-b border-outline-gray-2">
          <h3 class="text-sm font-semibold text-ink-gray-9">Config</h3>
        </div>
        <div class="p-4 flex gap-2">
          <input v-model="cfgKey" placeholder="key" class="border border-outline-gray-2 rounded px-3 py-2 flex-1 bg-surface-white text-ink-gray-9" />
          <input v-model="cfgValue" placeholder="value" class="border border-outline-gray-2 rounded px-3 py-2 flex-1 bg-surface-white text-ink-gray-9" />
          <Button @click="setConfig">Set</Button>
        </div>
      </div>

      <div class="bg-surface-white rounded-lg border border-outline-gray-2 shadow-sm">
        <div class="px-5 py-3 border-b border-outline-gray-2">
          <h3 class="text-sm font-semibold text-ink-gray-9">Output</h3>
        </div>
        <pre class="p-4 text-xs whitespace-pre-wrap font-mono text-ink-gray-7 max-h-96 overflow-auto">{{ output }}</pre>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { useRoute } from 'vue-router'
import axios from 'axios'
import { Button, PageHeader } from 'frappe-ui'
import LucideArrowLeft from '~icons/lucide/arrow-left'

const route = useRoute()
const site = ref(decodeURIComponent(route.params.name as string))
const output = ref('')
const appsOutput = ref('')
const maintenance = ref(false)
const devMode = ref(false)
const cfgKey = ref('')
const cfgValue = ref('')

async function run(fn: () => Promise<any>) {
  try { const { data } = await fn(); output.value = data.stdout || data.stderr || '' } catch (e: any) { output.value = e?.response?.data?.stderr || String(e) }
}
async function migrate() { await run(() => axios.post('/api/bench/sites/migrate', { site: site.value })) }
async function backup() { await run(() => axios.post('/api/bench/sites/backup', { site: site.value })) }
async function clearCache() { await run(() => axios.post('/api/bench/sites/clear-cache', { site: site.value })) }
async function useSite() { await run(() => axios.post('/api/bench/sites/use', { site: site.value })) }
async function toggleMaintenance() { maintenance.value = !maintenance.value; await run(() => axios.post('/api/bench/sites/maintenance', { site: site.value, on: maintenance.value })) }
async function toggleDevMode() { devMode.value = !devMode.value; await run(() => axios.post('/api/bench/sites/developer-mode', { site: site.value, on: devMode.value })) }
async function loadApps() {
  try { const { data } = await axios.post('/api/bench/sites/apps', { site: site.value }); appsOutput.value = data.stdout || data.stderr || '' } catch (e: any) { appsOutput.value = e?.response?.data?.stderr || String(e) }
}
async function setConfig() {
  await run(() => axios.post('/api/bench/sites/set-config', { site: site.value, key: cfgKey.value, value: cfgValue.value }))
}

onMounted(loadApps)
</script>
