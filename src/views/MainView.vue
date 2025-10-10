<script setup lang="ts">
import { ref, onMounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { checkStatus, authenticate } from '@tauri-apps/plugin-biometric';

const greetMsg = ref("");
const name = ref("");
const greetName = ref("");

// Biometric status and authentication results
const biometricStatus = ref({ isAvailable: false, error: null as string | null });
const authenticationResult = ref({ success: false, message: "", error: null as string | null });
const isChecking = ref(true);
const isAuthenticating = ref(false);

const options = {
  // Set true if you want the user to be able to authenticate using phone password
  allowDeviceCredential: false,
  cancelTitle: "Feature won't work if Canceled",

  // iOS only feature
  fallbackTitle: 'Sorry, authentication failed',

  // Android only features
  title: 'Tauri feature',
  subtitle: 'Authenticate to access the locked Tauri function',
  confirmationRequired: true,
};

onMounted(async () => {
  try {
    isChecking.value = true;
    const status = await checkStatus();
    biometricStatus.value = {
      isAvailable: status.isAvailable,
      error: status.error || null
    };
    
    if (status.isAvailable) {
      console.log('Yes! Biometric Authentication is available');
    } else {
      console.log(
        'No! Biometric Authentication is not available due to ' + status.error
      );
    }
  } catch (err: any) {
    biometricStatus.value = {
      isAvailable: false,
      error: err.message
    };
  } finally {
    isChecking.value = false;
  }

  try {
    isAuthenticating.value = true;
    await authenticate('This feature is locked', options);
    authenticationResult.value = {
      success: true,
      message: 'Hooray! Successfully Authenticated! We can now perform the locked Tauri function!',
      error: null
    };
    console.log(
      'Hooray! Successfully Authenticated! We can now perform the locked Tauri function!'
    );
  } catch (err: any) {
    authenticationResult.value = {
      success: false,
      message: '',
      error: err.message
    };
    console.log('Oh no! Authentication failed because ' + err.message);
  } finally {
    isAuthenticating.value = false;
  }
});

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

    <!-- Biometric Status Section -->
    <div class="biometric-section">
      <h2>Biometric Status</h2>
      <div v-if="isChecking" class="loading">
        檢查生物識別狀態中...
      </div>
      <div v-else class="status-card">
        <div class="status-item">
          <strong>可用性:</strong>
          <span :class="{ 'status-success': biometricStatus.isAvailable, 'status-error': !biometricStatus.isAvailable }">
            {{ biometricStatus.isAvailable ? '✓ 可用' : '✗ 不可用' }}
          </span>
        </div>
        <div v-if="biometricStatus.error" class="status-item">
          <strong>錯誤:</strong>
          <span class="error-message">{{ biometricStatus.error }}</span>
        </div>
      </div>
    </div>

    <!-- Authentication Section -->
    <div class="biometric-section">
      <h2>Authentication Result</h2>
      <div v-if="isAuthenticating" class="loading">
        驗證中...
      </div>
      <div v-else-if="authenticationResult.success || authenticationResult.error" class="status-card">
        <div class="status-item">
          <strong>驗證狀態:</strong>
          <span :class="{ 'status-success': authenticationResult.success, 'status-error': !authenticationResult.success }">
            {{ authenticationResult.success ? '✓ 驗證成功' : '✗ 驗證失敗' }}
          </span>
        </div>
        <div v-if="authenticationResult.message" class="status-item">
          <strong>訊息:</strong>
          <span class="success-message">{{ authenticationResult.message }}</span>
        </div>
        <div v-if="authenticationResult.error" class="status-item">
          <strong>錯誤:</strong>
          <span class="error-message">{{ authenticationResult.error }}</span>
        </div>
      </div>
      <div v-else class="status-card">
        <div class="status-item">
          <span class="info-message">等待驗證...</span>
        </div>
      </div>
    </div>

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

/* Biometric Status Styles */
.biometric-section {
  margin: 2rem 0;
  padding: 1.5rem;
  border: 1px solid #e0e0e0;
  border-radius: 8px;
  background-color: #f9f9f9;
}

.biometric-section h2 {
  margin-top: 0;
  margin-bottom: 1rem;
  color: #333;
  font-size: 1.25rem;
}

.status-card {
  background-color: white;
  padding: 1rem;
  border-radius: 6px;
  box-shadow: 0 2px 4px rgba(0, 0, 0, 0.1);
}

.status-item {
  display: flex;
  flex-direction: column;
  margin-bottom: 0.75rem;
  gap: 0.25rem;
}

.status-item:last-child {
  margin-bottom: 0;
}

.status-item strong {
  color: #555;
  font-weight: 600;
}

.status-success {
  color: #28a745;
  font-weight: 600;
}

.status-error {
  color: #dc3545;
  font-weight: 600;
}

.success-message {
  color: #155724;
  background-color: #d4edda;
  padding: 0.5rem;
  border-radius: 4px;
  border: 1px solid #c3e6cb;
  font-size: 0.9rem;
}

.error-message {
  color: #721c24;
  background-color: #f8d7da;
  padding: 0.5rem;
  border-radius: 4px;
  border: 1px solid #f5c6cb;
  font-size: 0.9rem;
}

.info-message {
  color: #0c5460;
  background-color: #d1ecf1;
  padding: 0.5rem;
  border-radius: 4px;
  border: 1px solid #bee5eb;
  font-size: 0.9rem;
}

.loading {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  color: #6c757d;
  font-style: italic;
}

.loading::before {
  content: "⟳";
  animation: spin 1s linear infinite;
}

@keyframes spin {
  0% { transform: rotate(0deg); }
  100% { transform: rotate(360deg); }
}

@media (max-width: 768px) {
  .biometric-section {
    padding: 1rem;
    margin: 1rem 0;
  }
  
  .status-item {
    flex-direction: column;
    align-items: flex-start;
  }
}
</style>
