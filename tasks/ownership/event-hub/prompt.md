# A re-entrant event bus

Implement `Bus<E>` and `Subscription<E>` in `src/lib.rs`: a single-threaded
event bus whose handlers may publish, subscribe and unsubscribe while an
event is being delivered. Standard library only, no `unsafe`. Keep every
public name and signature; replace the placeholder fields with your own.

- `Bus::new()` (and `Default`) makes an empty bus. Cloning a `Bus` gives
  another handle to the same bus.
- `subscribe(handler)` adds a handler and returns a `Subscription`.
  Handlers are called as `handler(&bus, &event)` in subscription order.
  Dropping the `Subscription`, or calling `cancel`, removes the handler and
  drops it (and whatever it captured) straight away; `forget` keeps the
  handler for as long as the bus lives. A `Subscription` may outlive the bus;
  dropping it then does nothing. Dropping the last `Bus` handle drops all
  handlers.
- `publish(event)` delivers the event to every current subscriber. When
  called from inside a handler it doesn't deliver straight away: the event
  is queued and delivered after the current event has reached every
  subscriber, so all handlers see events in the order they were published.
  A handler subscribed during a delivery receives only events published
  after it subscribed. A handler unsubscribed during a delivery (by itself
  or another handler) is never called again, not even for the current
  event.
- If a handler panics, the panic propagates out of `publish`; the bus must
  still work afterwards (events still queued at that point may be dropped).
- `subscribers()` counts live subscriptions; `delivered()` counts handler
  calls made so far.
