<template>
  <div class="flex h-screen bg-surface-white text-ink-gray-9">
    <Sidebar v-model:collapsed="collapsed" class="border-r border-outline-gray-2">
      <SidebarHeader class="px-3 py-3 border-b border-outline-gray-2">
        <div class="flex items-center gap-2">
          <span class="text-base font-semibold text-ink-gray-9">BenchGUI</span>
        </div>
        <p class="text-xs text-ink-gray-5 truncate mt-0.5">{{ benchRoot }}</p>
      </SidebarHeader>
      <div class="flex-1 overflow-y-auto p-2 space-y-0.5">
        <SidebarItem
          v-for="l in links"
          :key="l.to"
          :label="l.label"
          :route="l.to"
          :icon="l.icon"
        />
      </div>
      <SidebarCollapseToggle />
    </Sidebar>

    <div class="flex-1 flex flex-col overflow-hidden">
      <header class="sticky top-0 z-10 border-b border-outline-gray-2 bg-surface-white px-5 py-2.5">
        <div class="flex items-center justify-between h-7">
          <slot name="header" />
        </div>
      </header>
      <main class="flex-1 overflow-auto">
        <router-view />
      </main>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, watch, onMounted } from 'vue'
import axios from 'axios'
import {
  Sidebar,
  SidebarHeader,
  SidebarItem,
  SidebarCollapseToggle,
} from 'frappe-ui'
import LucideLayoutDashboard from '~icons/lucide/layout-dashboard'
import LucideServer from '~icons/lucide/server'
import LucidePackage from '~icons/lucide/package'
import LucideRocket from '~icons/lucide/rocket'
import LucideTerminal from '~icons/lucide/terminal'

const benchRoot = ref('')
const collapsed = ref(localStorage.collapsed === 'true')

const links = [
  { to: '/dashboard', label: 'Dashboard', icon: LucideLayoutDashboard },
  { to: '/sites', label: 'Sites', icon: LucideServer },
  { to: '/apps', label: 'Apps', icon: LucidePackage },
  { to: '/deployment', label: 'Deployment', icon: LucideRocket },
  { to: '/command', label: 'Command Runner', icon: LucideTerminal },
]

watch(collapsed, (v) => { localStorage.collapsed = String(v) })

onMounted(async () => {
  try {
    const { data } = await axios.get('/api/bench/info')
    benchRoot.value = data.bench_root || ''
  } catch (e) {
    benchRoot.value = 'not connected'
  }
})
</script>
