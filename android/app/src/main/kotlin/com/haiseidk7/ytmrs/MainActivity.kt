package com.haiseidk7.ytmrs

import com.google.androidgamesdk.GameActivity

class MainActivity : GameActivity() {
    companion object {
        init {
            System.loadLibrary("ytm_android_probe")
        }
    }
}
