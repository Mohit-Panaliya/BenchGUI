<template>
  <div>
    <div class="sticky top-0 z-10 shrink-0">
      <PageHeader>
        <div class="flex items-center justify-between w-full">
          <div>
            <h1 class="text-base font-semibold text-ink-gray-9">Apps</h1>
            <p class="text-xs text-ink-gray-5">Install and manage apps</p>
          </div>
        </div>
      </PageHeader>
    </div>

    <div class="p-5 space-y-4">
      <div class="bg-surface-white rounded-lg border border-outline-gray-2 shadow-sm">
        <div class="px-5 py-3 border-b border-outline-gray-2">
          <h3 class="text-sm font-semibold text-ink-gray-9">Get app from git</h3>
        </div>
        <div class="p-4 flex gap-2">
          <input v-model="getUrl" placeholder="https://github.com/.../app.git" class="border border-outline-gray-2 rounded px-3 py-2 flex-1 bg-surface-white text-ink-gray-9" />
          <input v-model="getBranch" placeholder="branch (optional)" class="border border-outline-gray-2 rounded px-3 py-2 w-40 bg-surface-white text-ink-gray-9" />
          <Button @click="getApp">Get</Button>
        </div>
      </div>

      <div class="bg-surface-white rounded-lg border border-outline-gray-2 shadow-sm">
        <div class="px-5 py-3 border-b border-outline-gray-2">
          <h3 class="text-sm font-semibold text-ink-gray-9">Install app to site</h3>
        </div>
        <div class="p-4 flex gap-2">
          <input v-model="inst.site" placeholder="site name" class="border border-outline-gray-2 rounded px-3 py-2 flex-1 bg-surface-white text-ink-gray-9" />
          <input v-model="inst.app" placeholder="app name" class="border border-outline-gray-2 rounded px-3 py-2 flex-1 bg-surface-white text-ink-gray-9" />
          <Button @click="install">Install</Button>
        </div>
      </div>

      <div class="bg-surface-white rounded-lg border border-outline-gray-2 shadow-sm">
        <div class="px-5 py-3 border-b border-outline-gray-2">
          <h3 class="text-sm font-semibold text-ink-gray-9">Remove / uninstall app from site</h3>
        </div>
        <div class="p-4 flex gap-2">
          <input v-model="rem.site" placeholder="site name" class="border border-outline-gray-2 rounded px-3 py-2 flex-1 bg-surface-white text-ink-gray-9" />
          <input v-model="rem.app" placeholder="app name" class="border border-outline-gray-2 rounded px-3 py-2 flex-1 bg-surface-white text-ink-gray-9" />
          <Button variant="subtle" @click="remove">Remove</Button>
          <Button variant="danger" @click="uninstall">Uninstall</Button>
        </div>
      </div>

      <div class="bg-surface-white rounded-lg border border-outline-gray-2 shadow-sm">
        <div class="px-5 py-3 border-b border-outline-gray-2 flex items-center justify-between">
          <h3 class="text-sm font-semibold text-ink-gray-9">Bench apps (versions)</h3>
          <Button size="sm" variant="subtle" @click="loadVersions">Refresh</Button>
        </div>
        <pre class="p-4 text-xs whitespace-pre-wrap font-mono text-ink-gray-7 max-h-96 overflow-auto">{{ versions }}</pre>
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
import { Button, PageHeader } from 'frappe-ui'

const output = ref('')
const versions = ref('')
const getUrl = ref('')
const getBranch = ref('')
const inst = ref({ site: '', app: '' })
const rem = ref({ site: '', app: '' })

async function run(fn: () => Promise<any>) {
  try { const { data } = await fn(); output.value = data.stdout || data.stderr || '' } catch (e: any) { output.value = e?.response?.data?.stderr || String(e) }
}
async function getApp() { await run(() => axios.post('/api/bench/apps/get', { url: getUrl.value, branch: getBranch.value || undefined })) }
async function install() { await run(() => axios.post('/api/bench/apps/install', inst.value)) }
async function remove() { await run(() => axios.post('/api/bench/apps/remove', rem.value)) }
async function uninstall() { await run(() => axios.post('/api/bench/apps/uninstall', rem.value)) }
async function loadVersions() {
  try { const { data } = await axios.get('/api/bench/apps'); versions.value = data.stdout || data.stderr || '' } catch (e: any) { versions.value = e?.response?.data?.stderr || String(e) }
}
</script>
