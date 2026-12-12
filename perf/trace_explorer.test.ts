import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2635 TraceExplorer: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2635" } });
  await measure(app, "2635 TraceExplorer theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
