import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2399 PipelineMap: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2399" } });
  await measure(app, "2399 PipelineMap mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2399 PIPELINEMAP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
