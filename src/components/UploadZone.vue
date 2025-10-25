<template>
  <div
    @drop.prevent="onDrop"
    @dragover.prevent
    @dragenter="isDragging = true"
    @dragleave="isDragging = false"
    :class="[
      'border-2 border-dashed rounded-lg p-8 text-center cursor-pointer transition-colors',
      isDragging ? 'border-blue-500 bg-blue-50' : 'border-gray-300 hover:border-gray-400'
    ]"
    @click="triggerFileInput"
  >
    <input
      ref="fileInput"
      type="file"
      accept="application/pdf"
      multiple
      @change="onFileInputChange"
      class="hidden"
    />
    <div class="flex flex-col items-center">
      <svg
        xmlns="http://www.w3.org/2000/svg"
        class="h-12 w-12 text-gray-400 mb-3"
        fill="none"
        viewBox="0 0 24 24"
        stroke="currentColor"
      >
        <path
          stroke-linecap="round"
          stroke-linejoin="round"
          stroke-width="2"
          d="M7 16a4 4 0 01-.88-7.903A5 5 0 1115.9 6L16 6a5 5 0 011 9.9M15 13l-3-3m0 0l-3 3m3-3v12"
        />
      </svg>
      <p class="text-sm text-gray-600">
        {{ isDragging ? 'ここにドロップ...' : 'PDFをドラッグ&ドロップ、またはクリックして選択' }}
      </p>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue';

const emit = defineEmits<{
  upload: [files: File[]];
}>();

const isDragging = ref(false);
const fileInput = ref<HTMLInputElement>();

const onDrop = (e: DragEvent) => {
  isDragging.value = false;
  const files = Array.from(e.dataTransfer?.files || []).filter(
    (file) => file.type === 'application/pdf'
  );
  if (files.length > 0) {
    emit('upload', files);
  }
};

const triggerFileInput = () => {
  fileInput.value?.click();
};

const onFileInputChange = (e: Event) => {
  const target = e.target as HTMLInputElement;
  const files = Array.from(target.files || []);
  if (files.length > 0) {
    emit('upload', files);
  }
  target.value = '';
};
</script>
