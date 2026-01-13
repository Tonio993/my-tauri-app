import { isPlatformBrowser } from '@angular/common';
import { Injectable, PLATFORM_ID, inject } from '@angular/core';

export interface Client {
  id: number;
  name: string;
  address: string;
  city: string;
  vat: string;
  unique_code: string;
}

export interface NewClient {
  name: string;
  address: string;
  city: string;
  vat: string;
  unique_code: string;
}

@Injectable({
  providedIn: 'root'
})
export class ClientService {
  private platformId = inject(PLATFORM_ID);
  private isBrowser = isPlatformBrowser(this.platformId);

  async getClients(): Promise<Client[]> {
    if (!this.isBrowser) return [];
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke('get_clients');
  }

  async getClientById(id: number): Promise<Client | null> {
    if (!this.isBrowser) return null;
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke('get_client_by_id', { id });
  }

  async createClient(client: NewClient): Promise<Client | null> {
    if (!this.isBrowser) return null;
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke('create_client', { client });
  }

  async deleteClient(id: number): Promise<void> {
    if (!this.isBrowser) return;
    const { invoke } = await import('@tauri-apps/api/core');
    await invoke('delete_client', { id });
  }
}
