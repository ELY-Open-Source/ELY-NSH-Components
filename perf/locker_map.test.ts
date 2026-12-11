import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0788 LockerMap: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0788" } });
  await measure(app, "0788 LockerMap mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0788 LOCKERMAP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
