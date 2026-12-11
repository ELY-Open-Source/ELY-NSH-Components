import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1937 CallMinimized: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1937" } });
  await measure(app, "1937 CallMinimized mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1937 CALLMINIMIZED");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
