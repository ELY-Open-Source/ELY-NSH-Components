import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2189 PumpControl: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2189" } });
  await measure(app, "2189 PumpControl mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2189 PUMPCONTROL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
