import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0355 PatchCable: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0355" } });
  await measure(app, "0355 PatchCable mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0355 PATCHCABLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
