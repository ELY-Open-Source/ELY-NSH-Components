import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0106 ScrollArea: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0106" } });
  await measure(app, "0106 ScrollArea mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0106 SCROLLAREA");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
