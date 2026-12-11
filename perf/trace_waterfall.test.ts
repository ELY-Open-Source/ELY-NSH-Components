import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1201 TraceWaterfall: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1201" } });
  await measure(app, "1201 TraceWaterfall mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1201 TRACEWATERFALL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
