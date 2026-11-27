/** Serialize browser operations per project, including background refresh.
 * Cancel stays independent so a long navigation never queues its own stop action.
 */
export type Invoker = <T>(
  command: string,
  args?: Record<string, unknown>,
) => Promise<T>;
const browserActions = new Set([
  "open",
  "close",
  "navigate",
  "input",
  "poll",
  "inspect",
  "refresh",
  "viewport",
  "tabs",
  "tab_new",
  "tab_switch",
  "tab_close",
  "history_back",
  "history_forward",
  "element_capture",
  "protection_status",
  "protection_enabled",
  "protection_rules",
  "protection_reset",
]);
export function createDesignTransport(invoke: Invoker) {
  const queues = new Map<string, Promise<void>>();
  return function dispatch<T>(
    project_id: string,
    action: string,
    data: Record<string, unknown> = {},
  ): Promise<T> {
    const send = () =>
      invoke<T>("design_mode", { action, data: { ...data, project_id } });
    if (!browserActions.has(action)) return send();
    const previous = queues.get(project_id) ?? Promise.resolve();
    const result = previous.then(send);
    const tail = result.then(
      () => {},
      () => {},
    );
    queues.set(project_id, tail);
    void tail.then(() => {
      if (queues.get(project_id) === tail) queues.delete(project_id);
    });
    return result;
  };
}
