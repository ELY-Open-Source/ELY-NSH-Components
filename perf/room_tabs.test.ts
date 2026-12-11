import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1522 RoomTabs: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1522" } });
  await measure(app, "1522 RoomTabs mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1522 ROOMTABS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
