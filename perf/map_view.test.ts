import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1634 MapView: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1634" } });
  await measure(app, "1634 MapView mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1634 MAPVIEW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
