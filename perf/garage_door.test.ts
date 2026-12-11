import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1511 GarageDoor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1511" } });
  await measure(app, "1511 GarageDoor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1511 GARAGEDOOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
