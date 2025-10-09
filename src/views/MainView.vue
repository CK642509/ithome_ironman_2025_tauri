<script setup lang="ts">
import { ref, onMounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { getCurrent, onOpenUrl } from '@tauri-apps/plugin-deep-link';

const greetMsg = ref("");
const name = ref("");
const greetName = ref("");

onMounted(async () => {
  testDeepLink();

  // 監聽新的 Deep Link 請求
  await onOpenUrl((urls) => {
    console.log('deep link:', urls);
    // 處理傳入的 URLs
  });
})

const testDeepLink = async () => {
  // 檢查是否透過 Deep Link 啟動
  const startUrls = await getCurrent();
  console.log('startUrls:', startUrls);
  if (startUrls) {
    // App was likely started via a deep link
    console.log('應用程式透過 Deep Link 啟動:', startUrls);
  }
};

async function greet() {
  // Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
  greetMsg.value = await invoke("greet", { name: name.value });
  greetName.value = name.value;
}
</script>

<template>
  <main class="container">
    <h1>Welcome to Tauri + Vue</h1>

    <div class="row">
      <a href="https://vite.dev" target="_blank">
        <img src="/vite.svg" class="logo vite" alt="Vite logo" />
      </a>
      <a href="https://tauri.app" target="_blank">
        <img src="/tauri.svg" class="logo tauri" alt="Tauri logo" />
      </a>
      <a href="https://vuejs.org/" target="_blank">
        <img src="../assets/vue.svg" class="logo vue" alt="Vue logo" />
      </a>
    </div>
    <p>Click on the Tauri, Vite, and Vue logos to learn more.</p>

    <form class="row" @submit.prevent="greet">
      <input id="greet-input" v-model="name" placeholder="Enter a name..." />
      <button type="submit">Greet</button>
    </form>
    <p>{{ greetMsg }}</p>
  </main>
</template>

<style scoped>
.logo.vite:hover {
  filter: drop-shadow(0 0 2em #747bff);
}

.logo.vue:hover {
  filter: drop-shadow(0 0 2em #249b73);
}
</style>
