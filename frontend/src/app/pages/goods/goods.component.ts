import { Component } from '@angular/core';
import { EntityListComponent, EntityConfig } from '../../components/entity-list/entity-list.component';
import { GoodsService, Goods, NewGoods } from '../../services/goods.service';

@Component({
  selector: 'app-goods',
  standalone: true,
  imports: [EntityListComponent],
  template: `
    <app-entity-list [config]="config"></app-entity-list>
  `
})
export class GoodsComponent {
  config: EntityConfig<Goods, NewGoods> = {
    title: 'Goods',
    getItems: () => this.goodsService.getGoods(),
    createItem: (item) => this.goodsService.createGoods(item),
    deleteItem: (id) => this.goodsService.deleteGoods(id),
    getId: (item) => item.id,
    getDisplayFields: (item) => [
      { label: 'Name', value: item.name }
    ],
    getFormFields: () => [
      { key: 'name', label: 'Name', type: 'text', required: true, placeholder: 'Enter goods name' }
    ],
    createNewItem: (formData) => ({
      name: formData['name']
    })
  };

  constructor(private goodsService: GoodsService) {}
}
