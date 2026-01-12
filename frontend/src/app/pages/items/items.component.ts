import { Component } from '@angular/core';
import { EntityListComponent, EntityConfig } from '../../components/entity-list/entity-list.component';
import { ItemService, Item, NewItem } from '../../services/item.service';

@Component({
  selector: 'app-items',
  standalone: true,
  imports: [EntityListComponent],
  template: `
    <app-entity-list [config]="config"></app-entity-list>
  `
})
export class ItemsComponent {
  config: EntityConfig<Item, NewItem> = {
    title: 'Item',
    getItems: () => this.itemService.getItems(),
    createItem: (item) => this.itemService.createItem(item),
    deleteItem: (id) => this.itemService.deleteItem(id),
    getId: (item) => item.id,
    getDisplayFields: (item) => [
      { label: 'Name', value: item.name },
      { label: 'Description', value: item.description },
      { label: 'Created At', value: item.created_at }
    ],
    getFormFields: () => [
      { key: 'name', label: 'Name', type: 'text', required: true, placeholder: 'Enter item name' },
      { key: 'description', label: 'Description', type: 'text', placeholder: 'Enter description (optional)' }
    ],
    createNewItem: (formData) => ({
      name: formData['name'],
      description: formData['description'] || undefined
    }),
    formatValue: (key, value) => {
      if (key === 'Created At' && value) {
        const date = new Date(value as string);
        return date.toLocaleString('it-IT');
      }
      return String(value || '-');
    }
  };

  constructor(private itemService: ItemService) {}
}
