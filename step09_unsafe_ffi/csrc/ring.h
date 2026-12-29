#ifndef RING_H
#define RING_H

#include <stddef.h>
#include <stdint.h>

typedef struct ring ring;

/* Returns NULL if capacity is 0 or memory runs out. */
ring *ring_new(size_t capacity);

/* r must come from ring_new and must not be used afterwards. */
void ring_free(ring *r);

/* If the ring is full, the oldest value is written to *evicted and 1 is
 * returned. Otherwise returns 0 and leaves *evicted alone. */
int ring_push(ring *r, int32_t value, int32_t *evicted);

/* Writes the oldest value to *out and returns 1. Returns 0 if empty. */
int ring_pop(ring *r, int32_t *out);

size_t ring_len(const ring *r);

/* Calls callback for each value, oldest first. */
void ring_for_each(const ring *r, void (*callback)(int32_t value, void *user), void *user);

/* Number of rings not freed yet. */
size_t ring_live(void);

#endif
