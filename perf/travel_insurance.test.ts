import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1837 TravelInsurance: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1837" } });
  await measure(app, "1837 TravelInsurance mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1837 TRAVELINSURANCE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
