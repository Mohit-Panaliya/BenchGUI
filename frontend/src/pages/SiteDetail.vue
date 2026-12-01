<template>
  <div class="p-5 space-y-6">
    <PageHeader :title="site" subtitle="Site details & operations" />
    <div class="flex gap-2">
      <Button variant="subtle" @click="$router.push('/sites')">← Back</Button>
    </div>

    <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
      <div class="bg-surface-white rounded-lg shadow p-4"><h3 class="font-medium mb-3">Operations</h3>
        <div class="space-y-2">
          <Button variant="solid" class="w-full" @click="migrate">Migrate</Button>
          <Button variant="subtle" class="w-full" @click="backup">Backup</Button>
          <Button variant="subtle" class="w-full" @click="clearCache">Clear cache</Button>
          <Button variant="subtle" class="w-full" @click="useSite">Set as default site</Button>
        </div>
      </div>
      <div class="bg-surface-white rounded-lg shadow p-4"><h3 class="font-medium mb-3">Modes</h3>
        <div class="space-y-3">
          <div class="flex items-center justify-between">
            <span>Maintenance mode</span>
            <Button size="sm" @click="toggleMaintenance">{{ maintenance ? 'Turn OFF' : 'Turn ON' }}</Button>
          </div>
          <div class="flex items-center justify-between">
            <span>Developer mode</span>
            <Button size="sm" @click="toggleDevMode">{{ devMode ? 'Turn OFF' : 'Turn ON' }}</Button>
          </div>
        </div>
      </div>
    </div>

    <div class="bg-surface-white rounded-lg shadow p-4"><h3 class="font-medium mb-3">Installed apps</h3>
      <Button size="sm" variant="subtle" @click="loadApps" class="mb-2">Refresh</Button>
      <pre class="text-xs whitespace-pre-wrap font-mono max-h-64 overflow-auto">{{ appsOutput }}</pre>
    </div>

    <div class="bg-surface-white rounded-lg shadow p-4"><h3 class="font-medium mb-3">Config</h3>
      <div class="flex gap-2 mb-2">
        <input v-model="cfgKey" placeholder="key" class="border rounded px-3 py-2 flex-1" />
        <input v-model="cfgValue" placeholder="value" class="border rounded px-3 py-2 flex-1" />
        <Button @click="setConfig">Set</Button>
      </div>
    </div>

    <div class="bg-surface-white rounded-lg shadow p-4"><h3 class="font-medium mb-3">Output</h3>
      <pre class="text-xs whitespace-pre-wrap font-mono max-h-96 overflow-auto">{{ output }}</pre>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { useRoute } from 'vue-router'
import axios from 'axios'
import { Button, Card, PageHeader } from 'frappe-ui'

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
