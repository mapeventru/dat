declare namespace ymaps {
    export function ready(): Promise<void>;

    export interface IEvent {
        get(name: string): any;
        preventDefault(): void;
        stopPropagation(): void;
    }

    export class Map {
        constructor(element: string | HTMLElement, options?: any);
        events: IEventManager;
        geoObjects: IGeoObjectCollection;
        setCenter(center: number[], zoom?: number, duration?: number): this;
        getCenter(options?: any): number[];
        setBounds(bounds: number[][], options?: any): this;
    }

    export interface IEventManager {
        add(types: string | string[], callback: (event: IEvent) => void, context?: any, priority?: number): this;
        remove(types: string | string[], callback: (event: IEvent) => void, context?: any, priority?: number): ThisParameterType;
    }

    export interface IGeoObjectCollection {
        add(child: IGeoObject): this;
        remove(child: IGeoObject): this;
        removeAll(): this;
        getBounds(): number[][] | null;
    }

    export interface IGeoObject {
        events: IEventManager;
    }

    export class Placemark implements IGeoObject {
        constructor(geometry: number[], properties?: any, options?: any);
        events: IEventManager;
        geometry: any;
        balloon: {
            open(): void;
            close(): void;
        };
    }

    export class GeoObjectCollection implements IGeoObjectCollection {
        constructor(features?: any, options?: any);
        events: IEventManager;
        add(child: IGeoObject): this;
        remove(child: IGeoObject): this;
        removeAll(): this;
        getBounds(): number[][] | null;
    }

    namespace multiRouter {
        class MultiRoute {
            constructor(model: {
                referencePoints: (string | [number, number])[],
                params?: { routingMode?: 'auto' | 'masstransit' | 'pedestrian' }
            }, options?: { boundsAutoApply?: boolean });
        }
    }
}

declare const ymaps: typeof ymaps;