import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2193 PidFaceplate: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2193" } });
  await measure(app, "2193 PidFaceplate mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2193 PIDFACEPLATE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
