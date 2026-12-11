import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0020 OtpInput: fills the cells and completes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0020" } });
  await app.press("0020 OTPINPUT");
  await measure(app, "0020 OtpInput code", async () => {
    for (let i = 0; i < 4; i++) {
      await app.type("label:6-DIGIT OTP VERIFICATION >> nth=0", "482901");
      await app.waitFor("VERIFIED: 482901");
      await app.clear("label:6-DIGIT OTP VERIFICATION >> nth=0");
    }
  });
}, 60_000);
