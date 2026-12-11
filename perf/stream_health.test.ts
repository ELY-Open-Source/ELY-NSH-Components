import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1483 StreamHealth: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1483" } });
  await measure(app, "1483 StreamHealth mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1483 STREAMHEALTH");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
