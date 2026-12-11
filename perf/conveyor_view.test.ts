import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2191 ConveyorView: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2191" } });
  await measure(app, "2191 ConveyorView mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2191 CONVEYORVIEW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
