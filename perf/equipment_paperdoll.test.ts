import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2112 EquipmentPaperdoll: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2112" } });
  await measure(app, "2112 EquipmentPaperdoll mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2112 EQUIPMENTPAPERDOLL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
