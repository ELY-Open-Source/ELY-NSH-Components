import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2198 PlcTagTable: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2198" } });
  await measure(app, "2198 PlcTagTable mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2198 PLCTAGTABLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
