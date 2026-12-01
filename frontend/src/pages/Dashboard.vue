<template>
  <div>
    <div class="sticky top-0 z-10 shrink-0">
      <PageHeader>
        <div class="flex items-center justify-between w-full">
          <div>
            <h1 class="text-base font-semibold text-ink-gray-9">Dashboard</h1>
            <p class="text-xs text-ink-gray-5">Bench overview and quick actions</p>
          </div>
        </div>
      </PageHeader>
    </div>

    <div class="p-5 space-y-6">
      <!-- Quick actions -->
      <div class="bg-surface-white rounded-lg border border-outline-gray-2 shadow-sm p-4">
        <div class="flex items-center gap-2 flex-wrap">
          <span class="text-xs font-medium text-ink-gray-5 mr-2">Quick actions:</span>
          <Button size="sm" variant="subtle" @click="quickMigrateAll">
            <template #prefix><LucideDatabase class="h-3.5 w-3.5" /></template>
            Migrate all
          </Button>
          <Button size="sm" variant="subtle" @click="quickBackupAll">
            <template #prefix><LucideDownload class="h-3.5 w-3.5" /></template>
            Backup all
          </Button>
          <Button size="sm" variant="subtle" @click="quickClearAll">
            <template #prefix><LucideRefreshCw class="h-3.5 w-3.5" /></template>
            Clear cache all
          </Button>
          <Button size="sm" variant="subtle" @click="router.push('/sites')">
            <template #prefix><LucideServer class="h-3.5 w-3.5" /></template>
            Sites
          </Button>
          <Button size="sm" variant="subtle" @click="router.push('/apps')">
            <template #prefix><LucidePackage class="h-3.5 w-3.5" /></template>
            Apps
          </Button>
          <Button size="sm" variant="subtle" @click="router.push('/deployment')">
            <template #prefix><LucideRocket class="h-3.5 w-3.5" /></template>
            Deploy
          </Button>
          <Button size="sm" variant="subtle" @click="router.push('/command')">
            <template #prefix><LucideTerminal class="h-3.5 w-3.5" /></template>
            Command
          </Button>
        </div>
      </div>

      <!-- Summary cards -->
      <div class="grid grid-cols-1 md:grid-cols-3 gap-4">
        <div class="bg-surface-white rounded-lg border border-outline-gray-2 p-4 shadow-sm">
          <div class="flex items-center gap-3">
            <div class="h-10 w-10 rounded-lg bg-surface-blue-2 flex items-center justify-center">
              <LucideServer class="h-5 w-5 text-ink-blue-7" />
            </div>
            <div>
              <div class="text-xs text-ink-gray-5">Bench root</div>
              <div class="text-sm font-medium text-ink-gray-9 truncate max-w-[200px]">{{ info.bench_root || '—' }}</div>
            </div>
          </div>
        </div>
        <div class="bg-surface-white rounded-lg border border-outline-gray-2 p-4 shadow-sm">
          <div class="flex items-center gap-3">
            <div class="h-10 w-10 rounded-lg bg-surface-green-2 flex items-center justify-center">
              <LucidePackage class="h-5 w-5 text-ink-green-7" />
            </div>
            <div>
              <div class="text-xs text-ink-gray-5">Bench version</div>
              <div class="text-sm font-medium text-ink-gray-9">{{ info.version || '—' }}</div>
            </div>
          </div>
        </div>
        <div class="bg-surface-white rounded-lg border border-outline-gray-2 p-4 shadow-sm">
          <div class="flex items-center gap-3">
            <div class="h-10 w-10 rounded-lg bg-surface-amber-2 flex items-center justify-center">
              <LucideCheckCircle class="h-5 w-5 text-ink-amber-7" />
            </div>
            <div>
              <div class="text-xs text-ink-gray-5">Valid bench</div>
              <div class="text-sm font-medium text-ink-gray-9">{{ info.is_bench_root ? 'Yes' : 'No' }}</div>
            </div>
          </div>
        </div>
      </div>

      <!-- Sites -->
      <div class="bg-surface-white rounded-lg border border-outline-gray-2 shadow-sm">
        <div class="px-5 py-3 border-b border-outline-gray-2 flex items-center justify-between">
          <h3 class="text-sm font-semibold text-ink-gray-9">Sites</h3>
          <Button variant="subtle" size="sm" @click="loadSites">Refresh</Button>
        </div>
        <div v-if="loadingSites" class="p-5 text-ink-gray-5 text-sm">Loading…</div>
        <div v-else class="p-5">
          <pre class="text-xs whitespace-pre-wrap font-mono text-ink-gray-7 max-h-64 overflow-auto">{{ sitesOutput }}</pre>
        </div>
      </div>

      <!-- Apps -->
      <div class="bg-surface-white rounded-lg border border-outline-gray-2 shadow-sm">
        <div class="px-5 py-3 border-b border-outline-gray-2 flex items-center justify-between">
          <h3 class="text-sm font-semibold text-ink-gray-9">Installed apps (bench-level)</h3>
          <Button variant="subtle" size="sm" @click="loadApps">Refresh</Button>
        </div>
        <div v-if="loadingApps" class="p-5 text-ink-gray-5 text-sm">Loading…</div>
        <div v-else class="p-5">
          <pre class="text-xs whitespace-pre-wrap font-mono text-ink-gray-7 max-h-64 overflow-auto">{{ appsOutput }}</pre>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import axios from 'axios'
import { Button, PageHeader } from 'frappe-ui'
import { useRouter } from 'vue-router'
import LucideServer from '~icons/lucide/server'
import LucidePackage from '~icons/lucide/package'
import LucideCheckCircle from '~icons/lucide/check-circle'
import LucideDatabase from '~icons/lucide/database'
import LucideDownload from '~icons/lucide/download'
import LucideRefreshCw from '~icons/lucide/refresh-cw'
import LucideRocket from '~icons/lucide/rocket'
import LucideTerminal from '~icons/lucide/terminal'

const router = useRouter()
const info = ref<any>({})
const sitesOutput = ref('')
const appsOutput = ref('')
const loadingSites = ref(true)
const loadingApps = ref(true)

async function quickMigrateAll() {
  const sites = (sitesOutput.value || '').split('\\n').map(s => s.trim().replace(/^\\*\\s*/, '')).filter(s => s && !s.toLowerCase().startsWith('available sites'))
  for (const s of sites) { try { await axios.post('/api/bench/sites/migrate', { site: s }) } catch (e) {} }
}
async function quickBackupAll() {
  const sites = (sitesOutput.value || '').split('\\n').map(s => s.trim().replace(/^\\*\\s*/, '')).filter(s => s && !s.toLowerCase().startsWith('available sites'))
  for (const s of sites) { try { await axios.post('/api/bench/sites/backup', { site: s }) } catch (e) {} }
}
async function quickClearAll() {
  const sites = (sitesOutput.value || '').split('\\n').map(s => s.trim().replace(/^\\*\\s*/, '')).filter(s => s && !s.toLowerCase().startsWith('available sites'))
  for (const s of sites) { try { await axios.post('/api/bench/sites/clear-cache', { site: s }) } catch (e) {} }
}

async function loadSites() {
  loadingSites.value = true
  try {
    const { data } = await axios.get('/api/bench/sites')
    sitesOutput.value = data.stdout || data.stderr || ''
  } catch (e: any) {
    sitesOutput.value = e?.response?.data?.stderr || String(e)
  } finally { loadingSites.value = false }
}

async function loadApps() {
  loadingApps.value = true
  try {
    const { data } = await axios.get('/api/bench/apps')
    appsOutput.value = data.stdout || data.stderr || ''
  } catch (e: any) {
    appsOutput.value = e?.response?.data?.stderr || String(e)
  } finally { loadingApps.value = false }
}

onMounted(async () => {
  try { const { data } = await axios.get('/api/bench/info'); info.value = data } catch (e) { info.value = {} }
  await loadSites()
  await loadApps()
})
</script>
