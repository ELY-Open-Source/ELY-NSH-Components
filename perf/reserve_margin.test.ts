import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2310 ReserveMargin: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2310" } });
  await measure(app, "2310 ReserveMargin mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2310 RESERVEMARGIN");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
