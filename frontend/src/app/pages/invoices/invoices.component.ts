import { Component, ViewChild } from '@angular/core';
import { EntityListComponent, EntityConfig } from '../../components/entity-list/entity-list.component';
import { InvoiceFormComponent } from '../../components/invoice-form/invoice-form.component';
import { InvoiceService, Invoice } from '../../services/invoice.service';
import { ShipService } from '../../services/ship.service';
import { ClientService } from '../../services/client.service';
import { CompanyService } from '../../services/company.service';
import { PortService } from '../../services/port.service';
import { QuayService } from '../../services/quay.service';

@Component({
  selector: 'app-invoices',
  standalone: true,
  imports: [EntityListComponent, InvoiceFormComponent],
  template: `
    <div class="invoices-page">
      <app-invoice-form (invoiceCreated)="onInvoiceCreated()"></app-invoice-form>
      <div class="invoices-list">
        <app-entity-list [config]="config" #entityList></app-entity-list>
      </div>
    </div>
  `,
  styles: [`
    .invoices-page {
      display: flex;
      flex-direction: column;
      gap: 30px;
    }
    .invoices-list {
      margin-top: 30px;
    }
  `]
})
export class InvoicesComponent {
  @ViewChild('entityList') entityList!: EntityListComponent<Invoice, never>;

  config: EntityConfig<Invoice, never> = {
    title: 'Invoice',
    getItems: () => this.invoiceService.getInvoices(),
    createItem: () => Promise.resolve(null), // Creation is handled by the nested form
    deleteItem: (id) => this.invoiceService.deleteInvoice(id),
    getId: (item) => item.id,
    getDisplayFields: (item) => [
      { label: 'Date', value: item.date },
      { 
        label: 'Ship', 
        value: item.id_ship,
        resolveValue: async (shipId: number) => {
          const ship = await this.shipService.getShipById(shipId);
          return ship ? ship.name : shipId;
        }
      },
      { 
        label: 'Client', 
        value: item.id_client,
        resolveValue: async (clientId: number) => {
          const client = await this.clientService.getClientById(clientId);
          return client ? client.name : clientId;
        }
      },
      { 
        label: 'Company', 
        value: item.id_company,
        resolveValue: async (companyId: number) => {
          const company = await this.companyService.getCompanyById(companyId);
          return company ? company.name : companyId;
        }
      },
      { 
        label: 'Port', 
        value: item.id_port,
        resolveValue: async (portId: number) => {
          const port = await this.portService.getPortById(portId);
          return port ? port.name : portId;
        }
      },
      { 
        label: 'Quay', 
        value: item.id_quay,
        resolveValue: async (quayId: number | undefined) => {
          if (!quayId) return undefined;
          const quay = await this.quayService.getQuayById(quayId);
          return quay ? quay.name : quayId;
        }
      }
    ],
    getFormFields: () => [], // No form fields - creation is handled by the nested form
    createNewItem: () => ({} as never)
  };

  constructor(
    private invoiceService: InvoiceService,
    private shipService: ShipService,
    private clientService: ClientService,
    private companyService: CompanyService,
    private portService: PortService,
    private quayService: QuayService
  ) {}

  onInvoiceCreated() {
    // Reload the invoice list when a new invoice is created
    if (this.entityList) {
      this.entityList.loadItems();
    }
  }
}
