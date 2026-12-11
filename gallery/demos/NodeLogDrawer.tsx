import { signal, View } from "nsh";
import { NodeLogDrawer } from "ely/ai";
import { Button } from "ely/ui";
import { sample } from "../samples/ai";

/** 2613 NodeLogDrawer: a node's log in a drawer: the node's name, its log lines filtered by level, and a key to copy them. */
export function Demo() {
  const open = signal(false);
  return (<View class="gap-4"><Button label={sample.log_open} onPress={() => open.set(true)} /> <NodeLogDrawer open={open()} node={sample.node_llm} lines={sample.node_log} onClose={() => open.set(false)} /></View>);
}
