import { Component, signal, OnInit, Output, EventEmitter } from '@angular/core';
import { CommonModule } from '@angular/common';
import { FormsModule } from '@angular/forms';
import { InvoiceService, NewInvoice, NewSection, NewPerformance } from '../../services/invoice.service';
import { ShipService } from '../../services/ship.service';
import { ClientService } from '../../services/client.service';
import { CompanyService } from '../../services/company.service';
import { PortService } from '../../services/port.service';
import { QuayService } from '../../services/quay.service';
import { ActivityService } from '../../services/activity.service';
import { SelectOption } from '../entity-list/entity-list.component';

@Component({
  selector: 'app-invoice-form',
  standalone: true,
  imports: [CommonModule, FormsModule],
  templateUrl: './invoice-form.component.html',
  styleUrls: ['./invoice-form.component.scss']
})
export class InvoiceFormComponent implements OnInit {
  @Output() invoiceCreated = new EventEmitter<void>();

  // Invoice fields
  date = signal<string>('');
  id_ship = signal<number>(0);
  id_client = signal<number>(0);
  id_company = signal<number>(0);
  id_port = signal<number>(0);
  id_quay = signal<number | undefined>(undefined);
  
  // Sections
  sections = signal<NewSection[]>([]);
  
  // Select options
  shipOptions = signal<SelectOption[]>([]);
  clientOptions = signal<SelectOption[]>([]);
  companyOptions = signal<SelectOption[]>([]);
  portOptions = signal<SelectOption[]>([]);
  quayOptions = signal<SelectOption[]>([]);
  activityOptions = signal<SelectOption[]>([]);
  
  isLoading = signal<boolean>(false);
  isSubmitting = signal<boolean>(false);

  constructor(
    private invoiceService: InvoiceService,
    private shipService: ShipService,
    private clientService: ClientService,
    private companyService: CompanyService,
    private portService: PortService,
    private quayService: QuayService,
    private activityService: ActivityService
  ) {}

  async ngOnInit() {
    this.isLoading.set(true);
    try {
      await Promise.all([
        this.loadShipOptions(),
        this.loadClientOptions(),
        this.loadCompanyOptions(),
        this.loadPortOptions(),
        this.loadQuayOptions(),
        this.loadActivityOptions()
      ]);
    } finally {
      this.isLoading.set(false);
    }
  }

  async loadShipOptions() {
    const ships = await this.shipService.getShips();
    this.shipOptions.set(ships.map(s => ({ value: s.id, label: s.name })));
  }

  async loadClientOptions() {
    const clients = await this.clientService.getClients();
    this.clientOptions.set(clients.map(c => ({ value: c.id, label: c.name })));
  }

  async loadCompanyOptions() {
    const companies = await this.companyService.getCompanies();
    this.companyOptions.set(companies.map(c => ({ value: c.id, label: c.name })));
  }

  async loadPortOptions() {
    const ports = await this.portService.getPorts();
    this.portOptions.set(ports.map(p => ({ value: p.id, label: p.name })));
  }

  async loadQuayOptions() {
    const quays = await this.quayService.getQuays();
    this.quayOptions.set(quays.map(q => ({ value: q.id, label: q.name })));
  }

  async loadActivityOptions() {
    const activities = await this.activityService.getActivities();
    this.activityOptions.set(activities.map(a => ({ value: a.id, label: a.name })));
  }

  addSection() {
    this.sections.update(sections => [
      ...sections,
      {
        type: 'INVOICE',
        discount: 0,
        performances: []
      }
    ]);
  }

  removeSection(index: number) {
    this.sections.update(sections => sections.filter((_, i) => i !== index));
  }

  addPerformance(sectionIndex: number) {
    this.sections.update(sections => {
      const updated = [...sections];
      updated[sectionIndex] = {
        ...updated[sectionIndex],
        performances: [
          ...updated[sectionIndex].performances,
          {
            id_activity: undefined,
            missing: false,
            title: '',
            price: 0
          }
        ]
      };
      return updated;
    });
  }

  removePerformance(sectionIndex: number, performanceIndex: number) {
    this.sections.update(sections => {
      const updated = [...sections];
      updated[sectionIndex] = {
        ...updated[sectionIndex],
        performances: updated[sectionIndex].performances.filter((_, i) => i !== performanceIndex)
      };
      return updated;
    });
  }

  updateSectionType(sectionIndex: number, type: string) {
    this.sections.update(sections => {
      const updated = [...sections];
      updated[sectionIndex] = { ...updated[sectionIndex], type };
      return updated;
    });
  }

  updateSectionDiscount(sectionIndex: number, discount: number) {
    this.sections.update(sections => {
      const updated = [...sections];
      updated[sectionIndex] = { ...updated[sectionIndex], discount };
      return updated;
    });
  }

  updatePerformance(sectionIndex: number, performanceIndex: number, field: keyof NewPerformance, value: any) {
    this.sections.update(sections => {
      const updated = [...sections];
      const perf: NewPerformance = { ...updated[sectionIndex].performances[performanceIndex] };
      (perf as any)[field] = value;
      updated[sectionIndex] = {
        ...updated[sectionIndex],
        performances: updated[sectionIndex].performances.map((p, i) => i === performanceIndex ? perf : p)
      };
      return updated;
    });
  }

  // Helper methods for template
  toNumber(value: string): number {
    return Number(value);
  }

  toNumberOrUndefined(value: string): number | undefined {
    return value ? Number(value) : undefined;
  }

  async submit() {
    // Validate invoice fields
    if (!this.date() || !this.id_ship() || !this.id_client() || !this.id_company() || !this.id_port()) {
      alert('Please fill in all required invoice fields');
      return;
    }

    // Validate sections
    if (this.sections().length === 0) {
      alert('Please add at least one section');
      return;
    }

    for (const section of this.sections()) {
      if (!section.type || section.discount < 0) {
        alert('Please fill in all required section fields');
        return;
      }
    }

    // Validate performances
    for (const section of this.sections()) {
      for (const perf of section.performances) {
        if (!perf.title || perf.price < 0) {
          alert('Please fill in all required performance fields');
          return;
        }
      }
    }

    this.isSubmitting.set(true);
    try {
      const invoiceData: NewInvoice = {
        date: this.date(),
        id_ship: this.id_ship(),
        id_client: this.id_client(),
        id_company: this.id_company(),
        id_port: this.id_port(),
        id_quay: this.id_quay() || undefined,
        sections: this.sections()
      };

      const created = await this.invoiceService.createInvoice(invoiceData);
      if (created) {
        alert('Invoice created successfully!');
        // Reset form
        this.date.set('');
        this.id_ship.set(0);
        this.id_client.set(0);
        this.id_company.set(0);
        this.id_port.set(0);
        this.id_quay.set(undefined);
        this.sections.set([]);
        // Emit event to notify parent component
        this.invoiceCreated.emit();
      }
    } catch (error) {
      console.error('Error creating invoice:', error);
      alert('Failed to create invoice');
    } finally {
      this.isSubmitting.set(false);
    }
  }
}
