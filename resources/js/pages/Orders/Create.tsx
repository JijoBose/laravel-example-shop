import { Form, Link } from '@inertiajs/react';

type Product = { id: number; name: string; price: string };

export default function Create({ products }: { products: Product[] }) {
    return (
        <main className="mx-auto max-w-lg p-8">
            <h1 className="text-2xl font-semibold">Place an order</h1>

            <Form action="/orders" method="post" className="mt-6 space-y-4">
                {({ errors, processing }) => (
                    <>
                        <div>
                            <label htmlFor="product_id" className="block">Product</label>
                            <select id="product_id" name="product_id" className="mt-1 w-full border p-2">
                                {products.map((product) => (
                                    <option key={product.id} value={product.id}>
                                        {product.name} ({product.price})
                                    </option>
                                ))}
                            </select>
                            {errors.product_id && <p className="text-red-600">{errors.product_id}</p>}
                        </div>

                        <div>
                            <label htmlFor="quantity" className="block">Quantity</label>
                            <input id="quantity" name="quantity" type="number" defaultValue={1} className="mt-1 w-full border p-2" />
                            {errors.quantity && <p className="text-red-600">{errors.quantity}</p>}
                        </div>

                        <button type="submit" disabled={processing} className="rounded bg-black px-4 py-2 text-white">
                            {processing ? 'Placing...' : 'Place order'}
                        </button>
                    </>
                )}
            </Form>

            <Link href="/products" className="mt-6 inline-block underline">Back to products</Link>
        </main>
    );
}
