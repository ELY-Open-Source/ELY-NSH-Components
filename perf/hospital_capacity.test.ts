import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2468 HospitalCapacity: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2468" } });
  await measure(app, "2468 HospitalCapacity mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2468 HOSPITALCAPACITY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
