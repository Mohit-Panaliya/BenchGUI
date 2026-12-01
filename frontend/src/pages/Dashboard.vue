<template>
  <div class="p-5 space-y-6">
    <PageHeader title="Dashboard" subtitle="Bench overview" />
    <div class="grid grid-cols-1 md:grid-cols-3 gap-4">
      <div class="bg-surface-white rounded-lg shadow p-4">
        <div class="text-sm text-ink-gray-5">Bench root</div>
        <div class="text-base font-medium mt-1 break-all">{{ info.bench_root || '—' }}</div>
      </div>
      <div class="bg-surface-white rounded-lg shadow p-4">
        <div class="text-sm text-ink-gray-5">Bench version</div>
        <div class="text-base font-medium mt-1">{{ info.version || '—' }}</div>
      </div>
      <div class="bg-surface-white rounded-lg shadow p-4">
        <div class="text-sm text-ink-gray-5">Valid bench</div>
        <div class="text-base font-medium mt-1">{{ info.is_bench_root ? 'Yes' : 'No' }}</div>
      </div>
    </div>
    <div class="bg-surface-white rounded-lg shadow p-4"><h3 class="font-medium mb-3">Sites</h3>
      <div v-if="loadingSites" class="text-ink-gray-5">Loading…</div>
      <div v-else class="text-sm whitespace-pre-wrap font-mono">{{ sitesOutput }}</div>
    </div>
    <div class="bg-surface-white rounded-lg shadow p-4"><h3 class="font-medium mb-3">Apps (bench-level)</h3>
      <div v-if="loadingApps" class="text-ink-gray-5">Loading…</div>
      <div v-else class="text-sm whitespace-pre-wrap font-mono">{{ appsOutput }}</div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import axios from 'axios'
import { Card, PageHeader } from 'frappe-ui'

const info = ref<any>({})
const sitesOutput = ref('')
const appsOutput = ref('')
const loadingSites = ref(true)
const loadingApps = ref(true)

onMounted(async () => {
  try { const { data } = await axios.get('/api/bench/info'); info.value = data } catch (e) { info.value = {} }
  try { const { data } = await axios.get('/api/bench/sites'); sitesOutput.value = data.stdout || data.stderr || '' } catch (e: any) { sitesOutput.value = e?.response?.data?.stderr || String(e) } finally { loadingSites.value = false }
  try { const { data } = await axios.get('/api/bench/apps'); appsOutput.value = data.stdout || data.stderr || '' } catch (e: any) { appsOutput.value = e?.response?.data?.stderr || String(e) } finally { loadingApps.value = false }
})
</script>
