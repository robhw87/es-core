# ESCore Engine Manual

## Brainstorming

lifecycle flow with CQRS modeling.

### Write Path

- boundary scope for ESCore
- boundary user Auth
- raw input validated and cast by command
- init command bus
- load state (from command bus) to check current state
- aggregate for implemented business process
- event the result of aggregate

### Read Path

- boundary scope for ESCore
- boundary user Auth
- raw input validated and cast by command
