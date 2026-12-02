// A small stand-in for Ziggy's `route()` helper. Laravel Rust has no named routes (links point at
// handlers instead), so the names the pages use are mapped to paths here. Keep this in sync with
// src/routes/web.rs.
const routes = {
    dashboard: '/dashboard',
    news: '/news',
    announcements: '/announcements',
    files: '/upload-files',
    users: '/users',
    'app-config': '/app-config',
    'profile.edit': '/profile',
    'profile.update': '/profile',
    'profile.destroy': '/profile',
    'password.update': '/password',
    logout: '/logout',
    login: '/login',
    register: '/register',
    'password.request': '/forgot-password',
    'password.email': '/forgot-password',
    'password.store': '/reset-password',
} as const;

export type RouteName = keyof typeof routes;

type Router = {
    current: (name: RouteName) => boolean;
};

export function route(): Router;
export function route(name: RouteName): string;
export function route(name?: RouteName): string | Router {
    if (name === undefined) {
        return {
            current: (name) => typeof window !== 'undefined' && window.location.pathname === routes[name],
        };
    }

    return routes[name];
}
