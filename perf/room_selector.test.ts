import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1795 RoomSelector: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1795" } });
  await measure(app, "1795 RoomSelector mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1795 ROOMSELECTOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
