export default function About({ shopName }: { shopName: string }) {
    return (
        <main className="p-8">
            <h1 className="text-2xl font-semibold">About {shopName}</h1>
            <p>Handmade goods, shipped with care.</p>
        </main>
    );
}
