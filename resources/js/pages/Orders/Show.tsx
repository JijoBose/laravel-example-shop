type Order = {
    id: number;
    quantity: number;
    total: string;
    status: string;
    product: { name: string };
};

export default function Show({ order }: { order: Order }) {
    return (
        <main className="mx-auto max-w-3xl p-8">
            <h1 className="text-2xl font-semibold">Order #{order.id}</h1>
            <p className="mt-2">{order.product.name} x {order.quantity}</p>
            <p className="mt-2">Total: {order.total}</p>
            <p className="mt-2">Status: {order.status}</p>
        </main>
    );
}
