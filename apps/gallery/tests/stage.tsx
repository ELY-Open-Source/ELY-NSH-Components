import { host, mount } from "nsh";
import { catalog } from "../catalog";

// Mounts the demo named in the launch parameter `demo`, as the gallery's stage does, for that component's test.
const name = host.params.demo;
const entry = catalog.find((e) => e.name === name);
if (!entry?.demo) throw new Error(`stage: no demo ${name}`);
const Demo = (await entry.demo()).default;
mount(() => <Demo />);
