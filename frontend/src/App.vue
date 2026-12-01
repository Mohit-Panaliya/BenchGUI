<template>
  <div class="min-h-screen flex">
    <aside class="w-60 bg-white border-r border-gray-200 flex flex-col">
      <div class="p-4 border-b border-gray-200">
        <h1 class="text-lg font-semibold text-gray-900">BenchGUI</h1>
        <p class="text-xs text-gray-500">Bench: {{ benchRoot }}</p>
      </div>
      <nav class="flex-1 p-2 space-y-1">
        <router-link v-for="l in links" :key="l.to" :to="l.to"
          class="block px-3 py-2 rounded-md text-sm text-gray-700 hover:bg-gray-100"
          active-class="bg-blue-50 text-blue-700 font-medium">
          {{ l.label }}
        </router-link>
      </nav>
    </aside>
    <main class="flex-1 p-6 overflow-auto">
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
  { to: '/command', label: 'Command Runner' },
  { to: '/deployment', label: 'Deployment' },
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
