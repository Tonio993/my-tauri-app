import { isPlatformBrowser } from '@angular/common';
import { Injectable, PLATFORM_ID, inject } from '@angular/core';

export interface Goods {
  id: number;
  name: string;
}

export interface NewGoods {
  name: string;
}

@Injectable({
  providedIn: 'root'
})
export class GoodsService {
  private platformId = inject(PLATFORM_ID);
  private isBrowser = isPlatformBrowser(this.platformId);

  async getGoods(): Promise<Goods[]> {
    if (!this.isBrowser) return [];
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke('get_goods');
  }

  async getGoodsById(id: number): Promise<Goods | null> {
    if (!this.isBrowser) return null;
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke('get_goods_by_id', { id });
  }

  async createGoods(goods: NewGoods): Promise<Goods | null> {
    if (!this.isBrowser) return null;
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke('create_goods', { goods });
  }

  async deleteGoods(id: number): Promise<void> {
    if (!this.isBrowser) return;
    const { invoke } = await import('@tauri-apps/api/core');
    await invoke('delete_goods', { id });
  }
}
