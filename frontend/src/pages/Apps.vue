<template>
  <div class="p-5 space-y-6">
    <PageHeader title="Apps" subtitle="Install apps to a site" />
    <div class="bg-surface-white rounded-lg shadow p-4"><h3 class="font-medium mb-3">Get app from git</h3>
      <div class="flex gap-2 mb-2">
        <input v-model="getUrl" placeholder="https://github.com/.../app.git" class="border rounded px-3 py-2 flex-1" />
        <input v-model="getBranch" placeholder="branch (optional)" class="border rounded px-3 py-2 w-40" />
        <Button @click="getApp">Get</Button>
      </div>
    </div>
    <div class="bg-surface-white rounded-lg shadow p-4"><h3 class="font-medium mb-3">Install app to site</h3>
      <div class="flex gap-2 mb-2">
        <input v-model="inst.site" placeholder="site name" class="border rounded px-3 py-2 flex-1" />
        <input v-model="inst.app" placeholder="app name" class="border rounded px-3 py-2 flex-1" />
        <Button @click="install">Install</Button>
      </div>
    </div>
    <div class="bg-surface-white rounded-lg shadow p-4"><h3 class="font-medium mb-3">Remove / uninstall app from site</h3>
      <div class="flex gap-2 mb-2">
        <input v-model="rem.site" placeholder="site name" class="border rounded px-3 py-2 flex-1" />
        <input v-model="rem.app" placeholder="app name" class="border rounded px-3 py-2 flex-1" />
        <Button variant="subtle" @click="remove">Remove</Button>
        <Button variant="danger" @click="uninstall">Uninstall</Button>
      </div>
    </div>
    <div class="bg-surface-white rounded-lg shadow p-4"><h3 class="font-medium mb-3">Bench apps (versions)</h3>
      <Button size="sm" variant="subtle" @click="loadVersions" class="mb-2">Refresh</Button>
      <pre class="text-xs whitespace-pre-wrap font-mono max-h-96 overflow-auto">{{ versions }}</pre>
    </div>
    <div class="bg-surface-white rounded-lg shadow p-4"><h3 class="font-medium mb-3">Output</h3>
      <pre class="text-xs whitespace-pre-wrap font-mono max-h-96 overflow-auto">{{ output }}</pre>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import axios from 'axios'
import { Button, Card, PageHeader } from 'frappe-ui'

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
