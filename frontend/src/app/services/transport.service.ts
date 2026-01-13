import { isPlatformBrowser } from '@angular/common';
import { Injectable, PLATFORM_ID, inject } from '@angular/core';

export interface Transport {
  id: number;
  id_section: number;
  id_goods: number;
  type: string;
  amount: number;
}

export interface NewTransport {
  id_section: number;
  id_goods: number;
  type: string;
  amount: number;
}

@Injectable({
  providedIn: 'root'
})
export class TransportService {
  private platformId = inject(PLATFORM_ID);
  private isBrowser = isPlatformBrowser(this.platformId);

  async getTransports(): Promise<Transport[]> {
    if (!this.isBrowser) return [];
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke('get_transports');
  }

  async getTransportById(id: number): Promise<Transport | null> {
    if (!this.isBrowser) return null;
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke('get_transport_by_id', { id });
  }

  async createTransport(transport: NewTransport): Promise<Transport | null> {
    if (!this.isBrowser) return null;
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke('create_transport', { transport });
  }

  async deleteTransport(id: number): Promise<void> {
    if (!this.isBrowser) return;
    const { invoke } = await import('@tauri-apps/api/core');
    await invoke('delete_transport', { id });
  }
}
