import { Component } from '@angular/core';
import { RouterModule } from '@angular/router';

@Component({
  selector: 'app-layout',
  standalone: true,
  imports: [RouterModule],
  templateUrl: './layout.component.html',
  styleUrls: ['./layout.component.scss']
})
export class LayoutComponent {
  menuItems = [
    { path: '/ports', label: 'Ports', icon: '⚓' },
    { path: '/quays', label: 'Quays', icon: '🏗️' },
    { path: '/goods', label: 'Goods', icon: '📦' },
    { path: '/activities', label: 'Activities', icon: '⚙️' },
    { path: '/ships', label: 'Ships', icon: '🚢' },
    { path: '/companies', label: 'Companies', icon: '🏢' },
    { path: '/clients', label: 'Clients', icon: '👥' },
    { path: '/invoices', label: 'Invoices', icon: '📄' },
    { path: '/transports', label: 'Transports', icon: '🚚' },
  ];
}
