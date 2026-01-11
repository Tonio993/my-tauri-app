import { CommonModule } from '@angular/common';
import { Component, computed, OnInit, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { Item, NewItem, TauriService } from './services/tauri';

@Component({
  selector: 'app-root',
  standalone: true,
  imports: [CommonModule, FormsModule],
  templateUrl: './app.html',
  styleUrls: ['./app.scss']
})
export class App implements OnInit {
  // IMPORTANTE: Specifica il tipo Item[] esplicitamente
  items = signal<Item[]>([]);
  newItemName = signal<string>('');
  newItemDescription = signal<string>('');
  isLoading = signal<boolean>(false);
  
  // Computed signal per il conteggio
  itemCount = computed(() => this.items().length);

  constructor(private tauriService: TauriService) {}

  async ngOnInit() {
    await this.loadItems();
  }

  async loadItems() {
    this.isLoading.set(true);
    try {
      const items = await this.tauriService.getItems();
      this.items.set(items);
    } catch (error) {
      console.error('Error loading items:', error);
    } finally {
      this.isLoading.set(false);
    }
  }

  async addItem() {
    if (!this.newItemName().trim()) {
      alert('Please enter an item name');
      return;
    }

    const newItem: NewItem = {
      name: this.newItemName().trim(),
      description: this.newItemDescription().trim() || undefined
    };

    try {
      const created = await this.tauriService.createItem(newItem);
      if (created) {
        this.newItemName.set('');
        this.newItemDescription.set('');
        await this.loadItems();
      }
    } catch (error) {
      console.error('Error creating item:', error);
      alert('Failed to create item');
    }
  }

  async deleteItem(id: number) {
    if (!confirm('Are you sure you want to delete this item?')) {
      return;
    }

    try {
      await this.tauriService.deleteItem(id);
      await this.loadItems();
    } catch (error) {
      console.error('Error deleting item:', error);
      alert('Failed to delete item');
    }
  }

  formatDate(dateString: string): string {
    const date = new Date(dateString);
    return date.toLocaleString('it-IT', {
      year: 'numeric',
      month: 'short',
      day: 'numeric',
      hour: '2-digit',
      minute: '2-digit',
      second: '2-digit'
    });
  }
}