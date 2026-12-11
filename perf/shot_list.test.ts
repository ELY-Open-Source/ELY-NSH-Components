import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1462 ShotList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1462" } });
  await measure(app, "1462 ShotList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1462 SHOTLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
