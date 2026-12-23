/* irq_lock.h: a spinlock that an interrupt handler or a softirq also takes has a type of its own.
 * [R:a-spinlock-disables-every-context-that-takes-it] spin_lock() on it does not compile; the only ways in
 * turn the other context off. Declare the lock with the type of the strongest context that takes it. */
#ifndef IRQ_LOCK_H
#define IRQ_LOCK_H
#include <linux/cleanup.h>
#include <linux/spinlock.h>
struct hardirq_lock { spinlock_t raw_; };
struct softirq_lock { spinlock_t raw_; };
#define hardirq_lock_init(l) spin_lock_init(&(l)->raw_)
#define softirq_lock_init(l) spin_lock_init(&(l)->raw_)
#define hardirq_lock(l, flags) spin_lock_irqsave(&(l)->raw_, flags)
static inline void hardirq_unlock(struct hardirq_lock *l, unsigned long flags) { spin_unlock_irqrestore(&l->raw_, flags); }
static inline void softirq_lock(struct softirq_lock *l) { spin_lock_bh(&l->raw_); }
static inline void softirq_unlock(struct softirq_lock *l) { spin_unlock_bh(&l->raw_); }
#endif
