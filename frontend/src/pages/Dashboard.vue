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
import LucideServer from '~icons/lucide/server'
import LucidePackage from '~icons/lucide/package'
import LucideCheckCircle from '~icons/lucide/check-circle'

const info = ref<any>({})
const sitesOutput = ref('')
const appsOutput = ref('')
const loadingSites = ref(true)
const loadingApps = ref(true)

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
