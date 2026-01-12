import { Component } from '@angular/core';
import { EntityListComponent, EntityConfig } from '../../components/entity-list/entity-list.component';
import { SectionService, Section, NewSection } from '../../services/section.service';
import { InvoiceService } from '../../services/invoice.service';

@Component({
  selector: 'app-sections',
  standalone: true,
  imports: [EntityListComponent],
  template: `
    <app-entity-list [config]="config"></app-entity-list>
  `
})
export class SectionsComponent {
  config: EntityConfig<Section, NewSection> = {
    title: 'Section',
    getItems: () => this.sectionService.getSections(),
    createItem: (item) => this.sectionService.createSection(item),
    deleteItem: (id) => this.sectionService.deleteSection(id),
    getId: (item) => item.id,
    getDisplayFields: (item) => [
      { 
        label: 'Invoice', 
        value: item.id_invoice,
        resolveValue: async (invoiceId: number) => {
          const invoices = await this.invoiceService.getInvoices();
          const invoice = invoices.find(i => i.id === invoiceId);
          return invoice ? `Invoice #${invoice.id} - ${invoice.date}` : `Invoice #${invoiceId}`;
        }
      },
      { label: 'Type', value: item.type },
      { label: 'Discount', value: item.discount }
    ],
    getFormFields: () => [
      { 
        key: 'id_invoice', 
        label: 'Invoice', 
        type: 'select', 
        required: true,
        getOptions: async () => {
          const invoices = await this.invoiceService.getInvoices();
          return invoices.map(i => ({ value: i.id, label: `Invoice #${i.id} - ${i.date}` }));
        }
      },
      { 
        key: 'type', 
        label: 'Type', 
        type: 'enum', 
        required: true,
        enumOptions: ['INVOICE', 'CREDIT', 'QUOTE']
      },
      { key: 'discount', label: 'Discount', type: 'number', required: true, placeholder: 'Enter discount' }
    ],
    createNewItem: (formData) => ({
      id_invoice: Number(formData['id_invoice']),
      type: formData['type'],
      discount: Number(formData['discount'])
    })
  };

  constructor(
    private sectionService: SectionService,
    private invoiceService: InvoiceService
  ) {}
}
