<script>
    import { onMount } from "svelte";

    onMount(async () => {
        // Verify that the window object is available (we are in the browser)
        if (typeof window !== "undefined") {
            try {
                // Dynamically import the init function and the run function
                const { default: init, run } = await import(
                    "$lib/game/game.js"
                );
                await init();
                run(); // Start the Bevy app
            } catch (error) {
                console.error("Failed to load WASM module:", error);
            }
        }
    });
</script>

<canvas id="bevy-canvas"></canvas>

<style>
    /* Ensure the canvas takes up the full space or is styled as needed */
    canvas {
        display: block;
        width: 100%;
        height: 100vh;
    }
</style>
