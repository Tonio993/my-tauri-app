import { isPlatformBrowser } from '@angular/common';
import { Injectable, PLATFORM_ID, inject } from '@angular/core';

export interface Ship {
  id: number;
  name: string;
  nationality: string;
  size: number;
  type: string;
}

export interface NewShip {
  name: string;
  nationality: string;
  size: number;
  type: string;
}

@Injectable({
  providedIn: 'root'
})
export class ShipService {
  private platformId = inject(PLATFORM_ID);
  private isBrowser = isPlatformBrowser(this.platformId);

  async getShips(): Promise<Ship[]> {
    if (!this.isBrowser) return [];
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke('get_ships');
  }

  async getShipById(id: number): Promise<Ship | null> {
    if (!this.isBrowser) return null;
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke('get_ship_by_id', { id });
  }

  async createShip(ship: NewShip): Promise<Ship | null> {
    if (!this.isBrowser) return null;
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke('create_ship', { ship });
  }

  async deleteShip(id: number): Promise<void> {
    if (!this.isBrowser) return;
    const { invoke } = await import('@tauri-apps/api/core');
    await invoke('delete_ship', { id });
  }
}
