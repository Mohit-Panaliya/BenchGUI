<template>
  <div class="flex h-screen bg-surface-white text-ink-gray-9">
    <aside class="w-60 shrink-0 border-r border-outline-gray-2 bg-surface-white flex flex-col">
      <div class="px-4 py-3 border-b border-outline-gray-2">
        <h1 class="text-base font-semibold text-ink-gray-9">BenchGUI</h1>
        <p class="text-xs text-ink-gray-5 truncate">{{ benchRoot }}</p>
      </div>
      <nav class="flex-1 p-2 space-y-0.5 overflow-y-auto">
        <router-link
          v-for="l in links"
          :key="l.to"
          :to="l.to"
          class="flex items-center gap-2 px-3 py-2 rounded-md text-sm text-ink-gray-7 hover:bg-surface-gray-2"
          active-class="bg-surface-blue-2 text-ink-blue-7 font-medium"
        >
          {{ l.label }}
        </router-link>
      </nav>
    </aside>
    <main class="flex-1 overflow-auto">
      <router-view />
    </main>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import axios from 'axios'

const benchRoot = ref('')
const links = [
  { to: '/dashboard', label: 'Dashboard' },
  { to: '/sites', label: 'Sites' },
  { to: '/apps', label: 'Apps' },
  { to: '/deployment', label: 'Deployment' },
  { to: '/command', label: 'Command Runner' },
]

onMounted(async () => {
  try {
    const { data } = await axios.get('/api/bench/info')
    benchRoot.value = data.bench_root || ''
  } catch (e) {
    benchRoot.value = 'not connected'
  }
})
</script>
