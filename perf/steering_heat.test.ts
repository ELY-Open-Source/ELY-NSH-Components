import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1675 SteeringHeat: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1675" } });
  await measure(app, "1675 SteeringHeat mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1675 STEERINGHEAT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
