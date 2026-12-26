import { Form } from '@inertiajs/react';

export default function Login() {
    return (
        <main className="mx-auto max-w-sm p-8">
            <h1 className="text-2xl font-semibold">Log in</h1>

            <Form action="/login" method="post" className="mt-6 space-y-4">
                {({ errors, processing }) => (
                    <>
                        <div>
                            <label htmlFor="email" className="block">Email</label>
                            <input id="email" name="email" type="email" className="mt-1 w-full border p-2" />
                            {errors.email && <p className="text-red-600">{errors.email}</p>}
                        </div>

                        <div>
                            <label htmlFor="password" className="block">Password</label>
                            <input id="password" name="password" type="password" className="mt-1 w-full border p-2" />
                            {errors.password && <p className="text-red-600">{errors.password}</p>}
                        </div>

                        <button type="submit" disabled={processing} className="rounded bg-black px-4 py-2 text-white">
                            Log in
                        </button>
                    </>
                )}
            </Form>
        </main>
    );
}
