# Gameplay Systems

**Status:** Blocked by the engine foundation; design outline only.

## 1. Purpose

The gameplay layer will implement the Action RPG on top of the custom engine. Rust is the primary language for game logic and gameplay systems.

Gameplay work must not bypass the engine's platform, renderer, or asset ownership boundaries.

## 2. Entry condition

Full RPG gameplay implementation is blocked until the engine has:

1. Created a native Win32 window and processed the required events.
2. Created a Vulkan Win32 surface.
3. Selected a compatible physical device and graphics/presentation queues.
4. Created a swapchain.
5. Presented a deterministic clear-only frame with no unresolved validation errors in the milestone test path.

This is the project's explicit gameplay gate. Completing only the Rust workspace bootstrap or Vulkan instance initialization does not satisfy it.

## 3. Expected future responsibilities

After the gate is accepted, gameplay may grow to include:

- Character movement and control.
- Camera control and follow behavior.
- Collision and physics integration.
- Interaction systems.
- RPG-specific entities, abilities, progression, and combat rules.

This list is a scope outline, not a finalized gameplay architecture.

## 4. Boundaries

- Gameplay code uses engine-facing APIs and does not call Win32 directly.
- Gameplay code does not own Vulkan objects or submit raw Vulkan commands.
- Runtime asset loading is provided by the engine asset layer.
- Platform input is translated into engine-level events before reaching gameplay.
- C++ remains reserved for standalone development tools unless a new architecture decision explicitly changes that policy.

## 5. Design questions deferred

Do not select an ECS, physics engine, scripting language, save format, networking model, or detailed combat architecture until a concrete gameplay prototype requires it. Any major dependency must follow the project's dependency review policy.

## 6. Testing

Future gameplay tests should distinguish deterministic simulation logic from integration tests that require a running renderer or platform. Simulation behavior should be testable independently wherever practical.

No gameplay implementation or gameplay milestone is currently recorded as complete.
