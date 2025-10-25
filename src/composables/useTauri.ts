import { invoke } from '@tauri-apps/api/core';
import type { Resource, LLMProvider } from '../types';

export function useTauri() {
  const uploadPdf = async (filename: string, pdfData: Uint8Array): Promise<string> => {
    return await invoke('upload_pdf', {
      filename,
      pdfData: Array.from(pdfData),
    });
  };

  const getResource = async (id: string): Promise<Resource> => {
    return await invoke('get_resource', { id });
  };

  const getContentBytes = async (id: string): Promise<Uint8Array> => {
    const bytes: number[] = await invoke('get_content_bytes', { id });
    return new Uint8Array(bytes);
  };

  const listResources = async (resourceType?: string): Promise<Resource[]> => {
    return await invoke('list_resources', { resourceType });
  };

  const searchResources = async (query: string): Promise<Resource[]> => {
    return await invoke('search_resources', { query });
  };

  const deleteResource = async (id: string): Promise<void> => {
    await invoke('delete_resource', { id });
  };

  const updateTags = async (id: string, tags: string[]): Promise<void> => {
    await invoke('update_tags', { id, tags });
  };

  const regenerateMarkdown = async (id: string): Promise<string> => {
    return await invoke('regenerate_markdown', { id });
  };

  const getAllTags = async (): Promise<string[]> => {
    return await invoke('get_all_tags');
  };

  const getProviders = async (): Promise<LLMProvider[]> => {
    return await invoke('get_providers');
  };

  const setProvider = async (provider: LLMProvider): Promise<void> => {
    await invoke('set_provider', { provider });
  };

  return {
    uploadPdf,
    getResource,
    getContentBytes,
    listResources,
    searchResources,
    deleteResource,
    updateTags,
    regenerateMarkdown,
    getAllTags,
    getProviders,
    setProvider,
  };
}
