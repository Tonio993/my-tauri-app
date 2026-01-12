import { Component } from '@angular/core';
import { EntityListComponent, EntityConfig } from '../../components/entity-list/entity-list.component';
import { TransportService, Transport, NewTransport } from '../../services/transport.service';
import { SectionService } from '../../services/section.service';
import { GoodsService } from '../../services/goods.service';

@Component({
  selector: 'app-transports',
  standalone: true,
  imports: [EntityListComponent],
  template: `
    <app-entity-list [config]="config"></app-entity-list>
  `
})
export class TransportsComponent {
  config: EntityConfig<Transport, NewTransport> = {
    title: 'Transport',
    getItems: () => this.transportService.getTransports(),
    createItem: (item) => this.transportService.createTransport(item),
    deleteItem: (id) => this.transportService.deleteTransport(id),
    getId: (item) => item.id,
    getDisplayFields: (item) => [
      { 
        label: 'Section', 
        value: item.id_section,
        resolveValue: async (sectionId: number) => {
          const sections = await this.sectionService.getSections();
          const section = sections.find(s => s.id === sectionId);
          return section ? `Section #${section.id} - ${section.type}` : `Section #${sectionId}`;
        }
      },
      { 
        label: 'Goods', 
        value: item.id_goods,
        resolveValue: async (goodsId: number) => {
          const goods = await this.goodsService.getGoods();
          const good = goods.find(g => g.id === goodsId);
          return good ? good.name : goodsId;
        }
      },
      { label: 'Type', value: item.type },
      { label: 'Amount', value: item.amount }
    ],
    getFormFields: () => [
      { 
        key: 'id_section', 
        label: 'Section', 
        type: 'select', 
        required: true,
        getOptions: async () => {
          const sections = await this.sectionService.getSections();
          return sections.map(s => ({ value: s.id, label: `Section #${s.id} - ${s.type}` }));
        }
      },
      { 
        key: 'id_goods', 
        label: 'Goods', 
        type: 'select', 
        required: true,
        getOptions: async () => {
          const goods = await this.goodsService.getGoods();
          return goods.map(g => ({ value: g.id, label: g.name }));
        }
      },
      { 
        key: 'type', 
        label: 'Type', 
        type: 'enum', 
        required: true,
        enumOptions: ['LOAD', 'UNLOAD']
      },
      { key: 'amount', label: 'Amount', type: 'number', required: true, placeholder: 'Enter amount' }
    ],
    createNewItem: (formData) => ({
      id_section: Number(formData['id_section']),
      id_goods: Number(formData['id_goods']),
      type: formData['type'],
      amount: Number(formData['amount'])
    })
  };

  constructor(
    private transportService: TransportService,
    private sectionService: SectionService,
    private goodsService: GoodsService
  ) {}
}
