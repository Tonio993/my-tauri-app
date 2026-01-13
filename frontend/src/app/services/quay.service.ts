import { isPlatformBrowser } from '@angular/common';
import { Injectable, PLATFORM_ID, inject } from '@angular/core';

export interface Quay {
  id: number;
  id_port: number;
  name: string;
}

export interface NewQuay {
  id_port: number;
  name: string;
}

@Injectable({
  providedIn: 'root'
})
export class QuayService {
  private platformId = inject(PLATFORM_ID);
  private isBrowser = isPlatformBrowser(this.platformId);

  async getQuays(): Promise<Quay[]> {
    if (!this.isBrowser) return [];
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke('get_quays');
  }

  async getQuayById(id: number): Promise<Quay | null> {
    if (!this.isBrowser) return null;
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke('get_quay_by_id', { id });
  }

  async createQuay(quay: NewQuay): Promise<Quay | null> {
    if (!this.isBrowser) return null;
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke('create_quay', { quay });
  }

  async deleteQuay(id: number): Promise<void> {
    if (!this.isBrowser) return;
    const { invoke } = await import('@tauri-apps/api/core');
    await invoke('delete_quay', { id });
  }
}
