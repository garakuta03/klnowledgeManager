import { ref, computed } from 'vue';
import { useTauri } from './useTauri';
import type { Resource } from '../types';

export function useResources() {
  const tauri = useTauri();
  const resources = ref<Resource[]>([]);
  const loading = ref(false);
  const selectedId = ref<string>();
  const searchQuery = ref<string>('');

  const selectedResource = computed(() =>
    resources.value.find((res) => res.id === selectedId.value)
  );

  const loadResources = async () => {
    loading.value = true;
    try {
      if (searchQuery.value) {
        resources.value = await tauri.searchResources(searchQuery.value);
      } else {
        resources.value = await tauri.listResources();
      }
    } catch (error) {
      console.error('Failed to load resources:', error);
    } finally {
      loading.value = false;
    }
  };

  const uploadResource = async (file: File) => {
    const arrayBuffer = await file.arrayBuffer();
    const uint8Array = new Uint8Array(arrayBuffer);

    try {
      loading.value = true;
      const id = await tauri.uploadPdf(file.name, uint8Array);
      await loadResources();
      selectedId.value = id;
    } catch (error) {
      console.error('Upload failed:', error);
      throw error;
    } finally {
      loading.value = false;
    }
  };

  const deleteResource = async (id: string) => {
    try {
      await tauri.deleteResource(id);
      if (selectedId.value === id) {
        selectedId.value = undefined;
      }
      await loadResources();
    } catch (error) {
      console.error('Delete failed:', error);
      throw error;
    }
  };

  const updateResourceTags = async (id: string, tags: string[]) => {
    try {
      await tauri.updateTags(id, tags);
      await loadResources();
    } catch (error) {
      console.error('Update tags failed:', error);
      throw error;
    }
  };

  return {
    resources,
    loading,
    selectedId,
    selectedResource,
    searchQuery,
    loadResources,
    uploadResource,
    deleteResource,
    updateResourceTags,
  };
}
