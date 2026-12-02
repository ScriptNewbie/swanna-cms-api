import { AxiosInstance } from 'axios';
import { route as appRoute } from '@/route';

declare global {
    interface Window {
        axios: AxiosInstance;
    }

    var route: typeof appRoute;
}
