import { isPlatformBrowser } from '@angular/common';
import { Injectable, PLATFORM_ID, inject } from '@angular/core';

export interface Performance {
  id: number;
  id_activity?: number;
  missing: boolean;
  title: string;
  price: number;
}

export interface Section {
  id: number;
  id_invoice: number;
  type: string;
  discount: number;
  performances: Performance[];
}

export interface Invoice {
  id: number;
  date: string;
  id_ship: number;
  id_client: number;
  id_company: number;
  id_port: number;
  id_quay?: number;
  sections: Section[];
}

export interface NewPerformance {
  id_activity?: number;
  missing: boolean;
  title: string;
  price: number;
}

export interface NewSection {
  type: string;
  discount: number;
  performances: NewPerformance[];
}

export interface NewInvoice {
  date: string;
  id_ship: number;
  id_client: number;
  id_company: number;
  id_port: number;
  id_quay?: number;
  sections: NewSection[];
}

@Injectable({
  providedIn: 'root'
})
export class InvoiceService {
  private platformId = inject(PLATFORM_ID);
  private isBrowser = isPlatformBrowser(this.platformId);

  async getInvoices(): Promise<Invoice[]> {
    if (!this.isBrowser) return [];
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke('get_invoices');
  }

  async getInvoiceById(id: number): Promise<Invoice | null> {
    if (!this.isBrowser) return null;
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke('get_invoice_by_id', { id });
  }

  async createInvoice(invoice: NewInvoice): Promise<Invoice | null> {
    if (!this.isBrowser) return null;
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke('create_invoice', { invoiceData: invoice });
  }

  async deleteInvoice(id: number): Promise<void> {
    if (!this.isBrowser) return;
    const { invoke } = await import('@tauri-apps/api/core');
    await invoke('delete_invoice', { id });
  }
}
