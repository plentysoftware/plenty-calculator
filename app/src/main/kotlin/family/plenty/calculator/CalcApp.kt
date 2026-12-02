package family.plenty.calculator

/** Plenty Calculator's application (Fossify's, which sets up the shared code). No server: everything stays here. */
class CalcApp : org.fossify.commons.FossifyApp() {
    override fun onCreate() {
        super.onCreate()
        family.plenty.share.PlentyData.app = CalcData
        family.plenty.welcome.PlentyWelcome.offerJoin = false
        family.plenty.welcome.PlentyWelcome.privacyNote = getString(R.string.calc_privacy_title) to getString(R.string.calc_privacy)
    }
}
