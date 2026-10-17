import { useMemo } from "react"
import { Background, Handle, Position, ReactFlow, type Edge, type Node, type NodeProps } from "@xyflow/react"
import "@xyflow/react/dist/style.css"
import type { PlanTask } from "@/lib/api"
import { StatusTag } from "@/components/workspace/panel"
import { cn } from "@/lib/utils"

type TaskNodeData = { task: PlanTask; status: string; selected: boolean; onSelect: (id: string) => void }
type TaskNode = Node<TaskNodeData, "task">

// Fixed node size: React Flow treats nodes with width/height as measured, so
// rebuilding them after a data refresh never leaves them hidden pending a resize.
const NODE_W = 216
const NODE_H = 100
const PROVIDER_LABEL = { claude: "Claude Code", codex: "Codex CLI" } as const

function TaskNodeView({ data }: NodeProps<TaskNode>) {
  return (
    <button
      type="button"
      onClick={() => data.onSelect(data.task.id)}
      aria-pressed={data.selected}
      aria-label={`Tarea ${data.task.id}, ${PROVIDER_LABEL[data.task.provider.name]}, estado ${data.status}`}
      className={cn(
        "nodrag h-[100px] w-[216px] cursor-pointer rounded-md border bg-sheet px-3 py-2.5 text-left shadow-[0_1px_0_rgba(25,28,36,0.06)] transition-colors hover:border-cobalt",
        data.selected ? "border-cobalt ring-2 ring-cobalt/25" : "border-ink/25",
      )}
    >
      <Handle type="target" position={Position.Left} isConnectable={false} className="!size-2 !border-0 !bg-ink/40" />
      <span className="type-data block truncate text-[0.8rem] text-ink">{data.task.id}</span>
      <span className="mt-0.5 block text-[0.8rem] text-ink-soft">{PROVIDER_LABEL[data.task.provider.name]}</span>
      <StatusTag status={data.status} className="mt-1.5" />
      <Handle type="source" position={Position.Right} isConnectable={false} className="!size-2 !border-0 !bg-ink/40" />
    </button>
  )
}

const nodeTypes = { task: TaskNodeView }

export default function DagView({ tasks, waves, statuses, selected, onSelect }: { tasks: PlanTask[]; waves: string[][]; statuses: Record<string, { status: string }>; selected: string | null; onSelect: (id: string) => void }) {
  const { nodes, edges } = useMemo(() => {
    const byId = new Map(tasks.map((t) => [t.id, t]))
    const nodes: TaskNode[] = waves.flatMap((wave, column) =>
      wave.map((id, row) => ({
        id,
        type: "task" as const,
        position: { x: column * 270, y: row * 118 - ((wave.length - 1) * 118) / 2 },
        data: { task: byId.get(id)!, status: statuses[id]?.status ?? "DESCONOCIDO", selected: selected === id, onSelect },
        width: NODE_W,
        height: NODE_H,
        draggable: false,
        connectable: false,
        selectable: false,
      })),
    )
    const edges: Edge[] = tasks.flatMap((t) =>
      t.depends_on.map((dep) => ({ id: `${dep}->${t.id}`, source: dep, target: t.id, type: "smoothstep", style: { stroke: "var(--color-ink)", strokeOpacity: 0.45, strokeWidth: 1.2 } })),
    )
    return { nodes, edges }
  }, [tasks, waves, statuses, selected, onSelect])

  return (
    <div className="h-[20rem] w-full overflow-hidden rounded-md border border-ink/15 bg-paper sm:h-[22rem]" role="group" aria-label="Grafo de dependencias del plan">
      <ReactFlow
        nodes={nodes}
        edges={edges}
        nodeTypes={nodeTypes}
        fitView
        fitViewOptions={{ padding: 0.2, maxZoom: 1.1 }}
        nodesDraggable={false}
        nodesConnectable={false}
        elementsSelectable={false}
        // A click handler keeps pointer events on otherwise non-interactive nodes.
        onNodeClick={(_, node) => onSelect(node.id)}
        minZoom={0.4}
        maxZoom={1.6}
        proOptions={{ hideAttribution: false }}
      >
        <Background gap={24} size={1} color="var(--color-rule)" />
      </ReactFlow>
    </div>
  )
}
