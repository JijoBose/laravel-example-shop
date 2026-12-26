import { Link } from '@inertiajs/react';

type Product = { id: number; name: string; description: string | null; price: string; stock: number };

export default function Show({ product, orderCount }: { product: Product; orderCount: number }) {
    return (
        <main className="mx-auto max-w-3xl p-8">
            <h1 className="text-2xl font-semibold">{product.name}</h1>
            <p className="mt-2">{product.description}</p>
            <p className="mt-2">Price: {product.price}</p>
            <p className="mt-2">Stock: {product.stock}</p>
            <p className="mt-2">Orders: {orderCount}</p>
            <Link href="/orders/create" className="mt-6 inline-block underline">Order this product</Link>
        </main>
    );
}
