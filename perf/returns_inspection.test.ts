import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0737 ReturnsInspection: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0737" } });
  await measure(app, "0737 ReturnsInspection mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0737 RETURNSINSPECTION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
