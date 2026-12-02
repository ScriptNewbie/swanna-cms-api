import { Head } from "@inertiajs/react";

interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    return (
        <>
            <Head title={String(error.status)} />
            <div className="flex min-h-screen items-center justify-center bg-gray-100 px-6">
                <main className="flex items-center gap-4 text-gray-500">
                    <span className="border-r border-gray-300 pr-4 text-lg font-medium text-gray-900">
                        {error.status}
                    </span>
                    <p className="text-sm">{error.message}</p>
                </main>
            </div>
        </>
    );
}
