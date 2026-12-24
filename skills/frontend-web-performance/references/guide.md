# Compressing a hero image barely helps

A controlled navigation takes 2,800 milliseconds to display the largest contentful image. Its trace attributes 500 milliseconds to the first response, 900 to resource discovery, 400 to transfer and 1,000 to render delay. Halving the transfer alone could save at most 200 milliseconds in this simplified schedule if all other phases remain fixed.

## Find what is waiting

The browser discovers the image only after a client script builds the hero. The image finishes downloading while the main thread processes unrelated product recommendations. First expose the responsive image in initial markup. Check that exactly the intended resource loads at each width. Then defer nonessential recommendation work and profile the resulting interaction path.

If a preload is considered, verify that it matches the selected image candidate and avoids competing with critical styles. Reserving the image's aspect ratio can prevent a separate layout shift while loading.

## Measure the result

Repeat cold and warm navigations on the same network and CPU profile. Confirm the largest candidate has not simply changed to a missing image placeholder. Report all four phases, transfer totals, subsequent interaction latency and layout shifts. Validate field impact only when comparable field samples are available.

[LCP optimization](https://web.dev/articles/optimize-lcp) · [INP optimization](https://web.dev/articles/optimize-inp) · [CLS optimization](https://web.dev/articles/optimize-cls)
