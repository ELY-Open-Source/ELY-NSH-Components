import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1721 TripLog: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1721" } });
  await measure(app, "1721 TripLog mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1721 TRIPLOG");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
