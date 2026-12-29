#include "ring.h"

#include <stdatomic.h>
#include <stdlib.h>

struct ring {
    size_t capacity;
    size_t head;
    size_t len;
    int32_t *data;
};

static atomic_size_t live;

ring *ring_new(size_t capacity) {
    if (capacity == 0) return NULL;
    ring *r = malloc(sizeof *r);
    if (!r) return NULL;
    r->data = calloc(capacity, sizeof *r->data);
    if (!r->data) {
        free(r);
        return NULL;
    }
    r->capacity = capacity;
    r->head = 0;
    r->len = 0;
    atomic_fetch_add(&live, 1);
    return r;
}

void ring_free(ring *r) {
    if (!r) return;
    free(r->data);
    free(r);
    atomic_fetch_sub(&live, 1);
}

int ring_push(ring *r, int32_t value, int32_t *evicted) {
    int full = r->len == r->capacity;
    if (full) ring_pop(r, evicted);
    r->data[(r->head + r->len) % r->capacity] = value;
    r->len++;
    return full;
}

int ring_pop(ring *r, int32_t *out) {
    if (r->len == 0) return 0;
    *out = r->data[r->head];
    r->head = (r->head + 1) % r->capacity;
    r->len--;
    return 1;
}

size_t ring_len(const ring *r) { return r->len; }

void ring_for_each(const ring *r, void (*callback)(int32_t, void *), void *user) {
    for (size_t i = 0; i < r->len; i++) {
        callback(r->data[(r->head + i) % r->capacity], user);
    }
}

size_t ring_live(void) { return atomic_load(&live); }
