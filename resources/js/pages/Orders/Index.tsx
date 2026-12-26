import { Link } from '@inertiajs/react';

type Order = { id: number; quantity: number; total: string; status: string; product: { name: string } };

export default function Index({ orders }: { orders: Order[] }) {
    return (
        <main className="mx-auto max-w-3xl p-8">
            <h1 className="text-2xl font-semibold">Your orders</h1>

            <ul className="mt-6 divide-y">
                {orders.map((order) => (
                    <li key={order.id} className="flex justify-between py-3">
                        <span>#{order.id} {order.product.name} x {order.quantity}</span>
                        <span>{order.total} ({order.status})</span>
                    </li>
                ))}
            </ul>

            <Link href="/orders/create" className="mt-6 inline-block underline">Place an order</Link>
        </main>
    );
}
