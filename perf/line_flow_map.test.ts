import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2305 LineFlowMap: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2305" } });
  await measure(app, "2305 LineFlowMap mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2305 LINEFLOWMAP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
