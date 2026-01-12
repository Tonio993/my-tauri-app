import { Component } from '@angular/core';
import { RouterModule } from '@angular/router';
import { CommonModule } from '@angular/common';

@Component({
  selector: 'app-layout',
  standalone: true,
  imports: [RouterModule, CommonModule],
  templateUrl: './layout.component.html',
  styleUrls: ['./layout.component.scss']
})
export class LayoutComponent {
  menuItems = [
    { path: '/items', label: 'Items', icon: '📦' },
    { path: '/ports', label: 'Ports', icon: '⚓' },
    { path: '/quays', label: 'Quays', icon: '🏗️' },
    { path: '/goods', label: 'Goods', icon: '📦' },
    { path: '/activities', label: 'Activities', icon: '⚙️' },
    { path: '/ships', label: 'Ships', icon: '🚢' },
    { path: '/companies', label: 'Companies', icon: '🏢' },
    { path: '/clients', label: 'Clients', icon: '👥' },
    { path: '/invoices', label: 'Invoices', icon: '📄' },
    { path: '/sections', label: 'Sections', icon: '📋' },
    { path: '/performances', label: 'Performances', icon: '🎭' },
    { path: '/transports', label: 'Transports', icon: '🚚' },
  ];
}
