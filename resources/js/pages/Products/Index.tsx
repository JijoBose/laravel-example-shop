import { Form, Link } from '@inertiajs/react';

type Product = { id: number; name: string; price: string; stock: number };
type Paginator = { data: Product[]; current_page: number; last_page: number };

export default function Index({ products, filters, total }: { products: Paginator; filters: { search: string | null }; total: number }) {
    return (
        <main className="mx-auto max-w-3xl p-8">
            <h1 className="text-2xl font-semibold">Products</h1>
            <p className="mt-2 text-sm text-gray-600">{total} products available</p>

            <Form action="/products" method="get" className="mt-4 flex gap-2">
                <input name="search" defaultValue={filters.search ?? ''} placeholder="Search" className="border p-2" />
                <button type="submit" className="rounded bg-black px-4 py-2 text-white">Search</button>
            </Form>

            <ul className="mt-6 divide-y">
                {products.data.map((product) => (
                    <li key={product.id} className="flex justify-between py-3">
                        <Link href={`/products/${product.id}`} className="underline">{product.name}</Link>
                        <span>{product.price}</span>
                    </li>
                ))}
            </ul>

            <p className="mt-4 text-sm">Page {products.current_page} of {products.last_page}</p>
        </main>
    );
}
