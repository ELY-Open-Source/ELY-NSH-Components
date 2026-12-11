import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1521 RoomCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1521" } });
  await measure(app, "1521 RoomCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1521 ROOMCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
