import { Component, computed, Input, OnInit, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';

export interface SelectOption {
  value: number;
  label: string;
}

export interface EntityConfig<T, TNew> {
  title: string;
  getItems: () => Promise<T[]>;
  createItem: (item: TNew) => Promise<T | null>;
  deleteItem: (id: number) => Promise<void>;
  getId: (item: T) => number;
  getDisplayFields: (item: T) => Array<{ 
    label: string; 
    value: string | number | boolean | undefined;
    resolveValue?: (value: any) => Promise<string | number | boolean | undefined>;
  }>;
  getFormFields: () => Array<{
    key: string;
    label: string;
    type: 'text' | 'number' | 'boolean' | 'date' | 'select' | 'enum';
    required?: boolean;
    placeholder?: string;
    getOptions?: () => Promise<SelectOption[]>;
    enumOptions?: string[];
  }>;
  createNewItem: (formData: Record<string, any>) => TNew;
  formatValue?: (key: string, value: any) => string;
}

@Component({
  selector: 'app-entity-list',
  standalone: true,
  imports: [FormsModule],
  templateUrl: './entity-list.component.html',
  styleUrls: ['./entity-list.component.scss']
})
export class EntityListComponent<T, TNew> implements OnInit {
  @Input() config!: EntityConfig<T, TNew>;

  items = signal<T[]>([]);
  isLoading = signal<boolean>(false);
  formData = signal<Record<string, any>>({});
  selectOptions = signal<Record<string, SelectOption[]>>({});
  resolvedValues = signal<Record<string, Record<string, string | number | boolean | undefined>>>({});
  
  itemCount = computed(() => this.items().length);

  async ngOnInit() {
    await this.loadItems();
    await this.loadSelectOptions();
    this.initializeForm();
  }

  async loadSelectOptions() {
    const fields = this.config.getFormFields();
    const optionsMap: Record<string, SelectOption[]> = {};
    
    for (const field of fields) {
      if (field.type === 'select' && field.getOptions) {
        try {
          const options = await field.getOptions();
          optionsMap[field.key] = options;
        } catch (error) {
          console.error(`Error loading options for ${field.key}:`, error);
          optionsMap[field.key] = [];
        }
      }
    }
    
    this.selectOptions.set(optionsMap);
  }

  initializeForm() {
    const fields = this.config.getFormFields();
    const initialData: Record<string, any> = {};
    fields.forEach(field => {
      if (field.type === 'boolean') {
        initialData[field.key] = false;
      } else if (field.type === 'number') {
        initialData[field.key] = 0;
      } else if (field.type === 'select' || field.type === 'enum') {
        initialData[field.key] = '';
      } else {
        initialData[field.key] = '';
      }
    });
    this.formData.set(initialData);
  }

  async loadItems() {
    this.isLoading.set(true);
    try {
      const items = await this.config.getItems();
      this.items.set(items);
      
      // Only resolve references for items that haven't been resolved yet
      const existingResolved = this.resolvedValues();
      const itemsToResolve = items.filter(item => {
        const itemId = this.config.getId(item);
        return !existingResolved[itemId];
      });
      
      if (itemsToResolve.length > 0) {
        await this.resolveReferences(itemsToResolve);
      } else {
        // Update resolved values to remove entries for items that no longer exist
        const currentIds = new Set(items.map(item => this.config.getId(item)));
        this.resolvedValues.update(resolved => {
          const updated: Record<string, Record<string, string | number | boolean | undefined>> = {};
          for (const [id, values] of Object.entries(resolved)) {
            if (currentIds.has(Number(id))) {
              updated[id] = values;
            }
          }
          return updated;
        });
      }
    } catch (error) {
      console.error('Error loading items:', error);
      alert('Failed to load items');
    } finally {
      this.isLoading.set(false);
    }
  }

  async resolveReferences(items: T[]) {
    const resolved: Record<string, Record<string, string | number | boolean | undefined>> = {};
    
    // Collect all resolution tasks
    const resolutionTasks: Promise<void>[] = [];
    
    for (const item of items) {
      const itemId = this.config.getId(item);
      const fields = this.config.getDisplayFields(item);
      resolved[itemId] = {};
      
      for (const field of fields) {
        if (field.resolveValue && field.value !== null && field.value !== undefined) {
          // Create a task for each resolution (run in parallel)
          resolutionTasks.push(
            field.resolveValue(field.value)
              .then(resolvedValue => {
                resolved[itemId][field.label] = resolvedValue;
              })
              .catch(error => {
                console.error(`Error resolving value for ${field.label}:`, error);
                resolved[itemId][field.label] = field.value;
              })
          );
        }
      }
    }
    
    // Wait for all resolutions to complete in parallel
    await Promise.all(resolutionTasks);
    
    this.resolvedValues.set(resolved);
  }

  async addItem() {
    const fields = this.config.getFormFields();
    const requiredFields = fields.filter(f => f.required);
    
    for (const field of requiredFields) {
      const value = this.formData()[field.key];
      if (!value && value !== 0 && value !== false) {
        alert(`Please enter ${field.label}`);
        return;
      }
    }

    this.isLoading.set(true);
    try {
      const newItem = this.config.createNewItem(this.formData());
      const created = await this.config.createItem(newItem);
      if (created) {
        // Optimistic update: add the new item immediately
        this.items.update(items => [...items, created]);
        
        // Resolve references for the new item only
        const newResolved: Record<string, Record<string, string | number | boolean | undefined>> = {};
        const itemId = this.config.getId(created);
        const fields = this.config.getDisplayFields(created);
        newResolved[itemId] = {};
        
        const resolutionTasks: Promise<void>[] = [];
        for (const field of fields) {
          if (field.resolveValue && field.value !== null && field.value !== undefined) {
            resolutionTasks.push(
              field.resolveValue(field.value)
                .then(resolvedValue => {
                  newResolved[itemId][field.label] = resolvedValue;
                })
                .catch(error => {
                  console.error(`Error resolving value for ${field.label}:`, error);
                  newResolved[itemId][field.label] = field.value;
                })
            );
          }
        }
        
        await Promise.all(resolutionTasks);
        
        // Merge with existing resolved values
        this.resolvedValues.update(existing => ({
          ...existing,
          ...newResolved
        }));
        
        // Reset form
        this.initializeForm();
      }
    } catch (error) {
      console.error('Error creating item:', error);
      alert('Failed to create item');
      // Reload items on error to ensure consistency
      await this.loadItems();
    } finally {
      this.isLoading.set(false);
    }
  }

  async deleteItem(id: number) {
    if (!confirm('Are you sure you want to delete this item?')) {
      return;
    }

    // Optimistic update: remove the item immediately (no loading state needed)
    this.items.update(items => items.filter(item => this.config.getId(item) !== id));
    
    // Remove resolved values for deleted item
    this.resolvedValues.update(resolved => {
      const updated = { ...resolved };
      delete updated[id];
      return updated;
    });
    
    try {
      // Delete from backend (fire and forget for better UX)
      await this.config.deleteItem(id);
    } catch (error) {
      console.error('Error deleting item:', error);
      alert('Failed to delete item');
      // Reload items on error to ensure consistency
      await this.loadItems();
    }
  }

  updateFormField(key: string, value: any) {
    this.formData.update(data => ({
      ...data,
      [key]: value
    }));
  }

  formatValue(key: string, value: any, itemId?: number): string {
    // Check if we have a resolved value for this field
    if (itemId !== undefined && this.resolvedValues()[itemId]?.[key] !== undefined) {
      const resolvedValue = this.resolvedValues()[itemId][key];
      if (this.config.formatValue) {
        return this.config.formatValue(key, resolvedValue);
      }
      if (resolvedValue === null || resolvedValue === undefined) {
        return '-';
      }
      if (typeof resolvedValue === 'boolean') {
        return resolvedValue ? 'Yes' : 'No';
      }
      if (typeof resolvedValue === 'number') {
        return resolvedValue.toString();
      }
      return String(resolvedValue);
    }
    
    // Fall back to original value
    if (this.config.formatValue) {
      return this.config.formatValue(key, value);
    }
    if (value === null || value === undefined) {
      return '-';
    }
    if (typeof value === 'boolean') {
      return value ? 'Yes' : 'No';
    }
    if (typeof value === 'number') {
      return value.toString();
    }
    return String(value);
  }

  getSelectOptions(key: string): SelectOption[] {
    return this.selectOptions()[key] || [];
  }
}
