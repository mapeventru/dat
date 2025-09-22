export interface Event {
    id: string;
    title: string;
    description: string;
    latitude: number;
    longitude: number;
    start_datetime: string;
    end_datetime: string;
    category_ids: number[];
    image_path: string;
}

export class MapEventApp {
    private map: ymaps.Map | null = null;
    private userLocation: { lat: number; lon: number } | null = null;
    private readonly apiBaseUrl = 'https://mapevent.ru/api/events';
    private id_to_category: Map<number, String>;
    private category_to_id: Map<String, number>;
    private refreshButton: HTMLButtonElement;
    private radiusSlider: HTMLInputElement;
    private categorySelect: HTMLSelectElement;
    private changeLocationButton: HTMLButtonElement;
    private menuToggle: HTMLDivElement;
    private controls: HTMLDivElement;
    private centerMarker: HTMLDivElement;
    private centerDot: HTMLDivElement;
    private isChangingLocation: boolean = false;
    private userPlacemark: ymaps.Placemark | null = null;

    constructor() {
        this.category_to_id = new Map<String, number>();
        this.id_to_category = new Map<number, String>();
        this.refreshButton = document.getElementById('refreshButton') as HTMLButtonElement;
        this.radiusSlider = document.getElementById('radiusFilter') as HTMLInputElement;
        this.categorySelect = document.getElementById('categoryFilter') as HTMLSelectElement;
        this.changeLocationButton = document.getElementById('changeLocationButton') as HTMLButtonElement;
        this.menuToggle = document.getElementById('menuToggle') as HTMLDivElement;
        this.controls = document.getElementById('controls') as HTMLDivElement;
        this.centerMarker = document.querySelector('.map-center-marker') as HTMLDivElement;
        this.centerDot = document.querySelector('.map-center-dot') as HTMLDivElement;

        this.hideCenterMarker();
        this.loadCategories();
        this.setupBalloonEvents();
        this.setupUIEvents();

        this.initMap();
    }

    private setupUIEvents(): void {
        this.refreshButton.addEventListener('click', () => this.handleRefresh());
        this.radiusSlider.addEventListener('input', this.updateRadiusDisplay.bind(this));
        this.categorySelect.addEventListener('change', () => this.handleFilterChange());
        this.changeLocationButton.addEventListener('click', () => this.toggleLocationChangeMode());

        // Menu on mobile
        this.menuToggle.addEventListener('click', () => {
            this.controls.classList.toggle('expanded');
        });

        // Menu on desktop
        const controlsHeader = this.controls.querySelector('.controls-header');
        if (controlsHeader) {
            controlsHeader.addEventListener('click', () => {
                this.controls.classList.toggle('collapsed');
            });
        }
    }

    private toggleLocationChangeMode(): void {
        this.isChangingLocation = !this.isChangingLocation;

        if (this.isChangingLocation) {
            this.changeLocationButton.textContent = 'Подтвердить изменение';
            this.changeLocationButton.classList.add('active');
            this.showCenterMarker();
            this.setupLocationChangeMode();
        } else {
            this.changeLocationButton.textContent = 'Изменить локацию';
            this.changeLocationButton.classList.remove('active');
            this.hideCenterMarker();
            this.cleanupLocationChangeMode();
        }
    }

    private showCenterMarker(): void {
        this.centerMarker.style.display = 'block';
        this.centerDot.style.display = 'block';
    }

    private hideCenterMarker(): void {
        this.centerMarker.style.display = 'none';
        this.centerDot.style.display = 'none';
    }

    private setupLocationChangeMode(): void {
        if (!this.map) return;

        const center = this.map.getCenter();
        this.userPlacemark = new ymaps.Placemark(center, {
            hintContent: "New location"
        }, {
            preset: 'islands#redIcon'
        });
        this.map.geoObjects.add(this.userPlacemark);

        this.map.events.add('boundschange', this.updateUserPlacemarkPosition.bind(this));
        this.map.events.add('actiontick', this.updateUserLocationPreview.bind(this));
    }

    private updateUserLocationPreview(): void {
        if (!this.map) return;
        const center = this.map.getCenter();

        if (this.isChangingLocation) {
            if (!this.userPlacemark) {
                this.userPlacemark = new ymaps.Placemark(center, {
                    hintContent: "New location"
                }, {
                    preset: 'islands#redIcon',
                    zIndex: 1000
                });
                this.map.geoObjects.add(this.userPlacemark);
            } else {
                this.userPlacemark.geometry?.setCoordinates(center);
            }
        }
    }

    private updateUserPlacemarkPosition(): void {
        if (!this.map || !this.userPlacemark) return;
        const center = this.map.getCenter();
        this.userPlacemark.geometry?.setCoordinates(center);
    }

    private cleanupLocationChangeMode(): void {
        if (!this.map) return;

        this.map.events.remove('boundschange', this.updateUserPlacemarkPosition.bind(this));
        this.map.events.remove('actiontick', this.updateUserLocationPreview.bind(this));

        const center = this.map.getCenter();
        this.userLocation = {
            lat: center[0],
            lon: center[1]
        };

        if (this.userPlacemark) {
            this.map.geoObjects.remove(this.userPlacemark);
            this.userPlacemark = null;
        }

        this.loadEvents();
    }

    private async loadCategories(): Promise<void> {
        try {
            const response = await fetch('/api/events/categories');
            if (!response.ok) throw new Error('Failed to load categories');

            const responseJson = await response.json();
            const categories: Array<{ id: number, name: string }> = responseJson.categories;

            const categoryNames = categories.map(c => this.formatCategoryName(c.name));
            this.populateCategoryFilter(categoryNames);

            categories.forEach(category => {
                const categoryId = category.id;
                const categoryName = this.formatCategoryName(category.name);
                this.category_to_id.set(categoryName, categoryId);
                this.id_to_category.set(categoryId, categoryName);
            });

        } catch (error) {
            console.error('Error loading categories:', error);
        }
    }

    private populateCategoryFilter(categories: string[]): void {
        this.categorySelect.innerHTML = '';

        categories.forEach(category => {
            const option = document.createElement('option');
            option.value = category[1];
            option.textContent = this.formatCategoryName(category[1]);
            this.categorySelect.appendChild(option);
        });

        this.categorySelect.multiple = true;
    }

    private formatCategoryName(category: string): string {
        // "music" => "Music", "food_drink" => "Food & Drink"
        return category
            .split('_')
            .map(word => word.charAt(0).toUpperCase() + word.slice(1))
            .join(' ');
    }


    private handleFilterChange(): void {
        if (this.userLocation) {
            this.loadEvents();
        }
    }

    private getSelectedCategories(): number[] {
        const options = Array.from(this.categorySelect.selectedOptions);
        return options.map(option => this.category_to_id.get(option.value)!); //.filter(Boolean);
    }

    private async getUserLocation(): Promise<void> {
        return new Promise((resolve, reject) => {
            if (navigator.geolocation) {
                navigator.geolocation.getCurrentPosition(
                    (position) => {
                        this.userLocation = {
                            lat: position.coords.latitude,
                            lon: position.coords.longitude
                        };
                        resolve();
                    },
                    (error) => {
                        console.error("Geolocation error:", error);
                        reject(error);
                    }
                );
            } else {
                reject(new Error("Geolocation not supported"));
            }
        });
    }

    private getCurrentRadius(): number {
        return parseInt(this.radiusSlider.value);
    }

    private updateRadiusDisplay(): void {
        const radiusValue = document.getElementById('radiusValue');
        if (radiusValue) {
            radiusValue.textContent = `${this.getCurrentRadius()} км`;
        }
    }

    private async handleRefresh(): Promise<void> {
        try {
            if (!this.userLocation) {
                await this.getUserLocation();
            }
            await this.loadEvents();
        } catch (error) {
            console.error("Refresh failed:", error);
            alert("Could not refresh events. Please try again.");
        }
    }

    private initMap(): void {
        ymaps.ready().then(() => {
            this.map = new ymaps.Map('map', {
                center: [55.751244, 37.618423],
                zoom: 10,
            });
            this.loadEvents();
        }).catch(console.error);
    }

    private async loadEvents(): Promise<void> {
        if (!this.userLocation) {
            console.error('Error: userLocation is null');
            return;
        }
        if (!this.map) {
            console.error('Error map is null');
            return;
        }

        const selectedCategories: number[] = this.getSelectedCategories();
        let category_filter = null;
        if (selectedCategories.length > 0) {
            category_filter = {
                category_ids: selectedCategories,
            }
        }
        const requestBody = {
            datetime_filter: null,
            coordinate_filter: {
                target_coordinates: {
                    latitude: this.userLocation.lat,
                    longitude: this.userLocation.lon,
                },
                distance_km: this.getCurrentRadius()
            },
            category_filter: category_filter,
            location_filter: null,
            amount_limit: null
        };
        try {
            const response = await fetch(`${this.apiBaseUrl}/search`, {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify(requestBody)
            });
            const events_map = await response.json();
            // console.info('Events Map:', events_map);
            const events: Event[] = events_map["events"];
            // console.info('Events:', events);
            this.displayEvents(events);
        } catch (error) {
            console.error('Error loading events:', error);
            throw error;
        }
    }

    private async displayEvents(events: Event[]): Promise<void> {
        if (!this.map) return;

        this.map.geoObjects.removeAll();
        const collection = new ymaps.GeoObjectCollection();

        for (const event of events) {
            const placemark = this.createPlacemark(event);
            collection.add(placemark);
        }

        this.map.geoObjects.add(collection);
        const bounds = collection.getBounds();
        if (bounds) {
            this.map.setBounds(bounds, { checkZoomRange: true });
        }
    }

    private createPlacemark(event: Event): ymaps.Placemark {
        return new ymaps.Placemark(
            [event.latitude, event.longitude],
            {
                balloonContentHeader: event.title,
                balloonContentBody: this.createBalloonContent(event),
                balloonContentFooter: "Окончание:" + new Date(event.end_datetime).toLocaleString()
            },
            {
                preset: 'islands#blueIcon',
                balloonCloseButton: true
            }
        );
    }

    private createBalloonContent(event: Event): string {
        let description = event.description.replace(/\\n/g, "<br />");
        return `
            <div class="event-balloon">
                <!--<h3>${event.title}</h3>-->
                <p>${description}</p>
                <!--<p><strong>Широта:</strong> ${event.latitude}</p>-->
                <!--<p><strong>Долгота:</strong> ${event.longitude}</p>-->
                <p><strong>Начало:</strong> ${new Date(event.start_datetime).toLocaleString()}</p>
                <p><strong>Категории:</strong> ${event.category_ids.map((id) => this.id_to_category.get(id)!).join(', ')}</p>
                <button class="build-route-btn" 
                        data-lat="${event.latitude}" 
                        data-lon="${event.longitude}">
                    Построить маршрут
                </button>
            </div>
        `;
    }

    private setupBalloonEvents() {
        document.addEventListener('click', (e) => {
            const button = (e.target as Element).closest('.build-route-btn');
            if (button) {
                const lat = parseFloat(button.getAttribute('data-lat')!);
                const lon = parseFloat(button.getAttribute('data-lon')!);
                this.buildRoute(lat, lon);
            }
        });
    }


    public buildRoute(target_lat: number, target_lon: number) {
        if (!this.map) return;
        if (!this.userLocation) return;

        var startPoint = [this.userLocation["lat"]!, this.userLocation["lon"]!] as [number, number];
        var endPoint = [target_lat, target_lon] as [number, number];
        // multi-route
        var multiRoute = new ymaps.multiRouter.MultiRoute({
            referencePoints: [
                startPoint,
                endPoint
            ],
            params: {
                routingMode: "auto"
            }
        }, {
            boundsAutoApply: true
        });
        this.map.geoObjects.removeAll();
        this.map.geoObjects.add(multiRoute as ymaps.IGeoObject);
        var startPlacemark = new ymaps.Placemark(startPoint, {
            hintContent: "Моя локация"
        });
        var endPlacemark = new ymaps.Placemark(endPoint, {
            hintContent: "Место назначения"
        });
        this.map.geoObjects.add(startPlacemark).add(endPlacemark);
    }
}