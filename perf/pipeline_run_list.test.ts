import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1179 PipelineRunList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1179" } });
  await measure(app, "1179 PipelineRunList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1179 PIPELINERUNLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
