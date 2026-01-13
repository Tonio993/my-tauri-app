import { isPlatformBrowser } from '@angular/common';
import { Injectable, PLATFORM_ID, inject } from '@angular/core';

export interface Port {
  id: number;
  name: string;
}

export interface NewPort {
  name: string;
}

@Injectable({
  providedIn: 'root'
})
export class PortService {
  private platformId = inject(PLATFORM_ID);
  private isBrowser = isPlatformBrowser(this.platformId);

  async getPorts(): Promise<Port[]> {
    if (!this.isBrowser) return [];
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke('get_ports');
  }

  async getPortById(id: number): Promise<Port | null> {
    if (!this.isBrowser) return null;
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke('get_port_by_id', { id });
  }

  async createPort(port: NewPort): Promise<Port | null> {
    if (!this.isBrowser) return null;
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke('create_port', { port });
  }

  async deletePort(id: number): Promise<void> {
    if (!this.isBrowser) return;
    const { invoke } = await import('@tauri-apps/api/core');
    await invoke('delete_port', { id });
  }
}
