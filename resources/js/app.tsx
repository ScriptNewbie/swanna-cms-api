import "./bootstrap";
import "../css/app.css";

import { createRoot } from "react-dom/client";
import { createInertiaApp, router } from "@inertiajs/react";
import type { ComponentType } from "react";

const appName = "św. Anna CMS";

createInertiaApp({
    title: (title) => (title ? `${title} - ${appName}` : appName),
    resolve: (name) => {
        const pages = import.meta.glob<{ default: ComponentType }>("./Pages/**/*.tsx");

        return pages[`./Pages/${name}.tsx`]().then((page) => page.default);
    },
    setup({ el, App, props }) {
        createRoot(el!).render(<App {...props} />);
    },
    progress: {
        color: "#4B5563",
    },
});

// The Laravel Rust dev server restarts on every Rust change; reload the page data afterwards...
if (import.meta.env.DEV && typeof document !== "undefined") {
    document.addEventListener("laravel:restarted", (event) => {
        event.preventDefault();
        router.reload();
    });
}
