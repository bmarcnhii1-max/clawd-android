package com.clawd.pet

import android.content.Context
import android.media.AudioAttributes
import android.media.AudioFormat
import android.media.AudioManager
import android.media.AudioTrack
import kotlin.math.sin
import kotlin.random.Random

/**
 * Звуки питомца без единого аудиофайла: всё синтезируется в PCM на лету.
 * Параметры тонов (частоты, длительности, огибающие) — в Rust-ядре (sounds);
 * здесь только синтез сэмплов и вывод через AudioTrack.
 * Полный офлайн, ноль ассетов. Короткие и тихие; в беззвучном режиме молчим.
 */
object PetSounds {
    private const val RATE = 22050

    // Один очередь-поток вместо нового Thread на каждый звук:
    // быстрые тапы «Кормить» раньше плодили пачку AudioTrack поверх друг друга.
    private val executor = java.util.concurrent.Executors.newSingleThreadExecutor()

    private fun allowed(ctx: Context): Boolean {
        if (!Prefs(ctx).sounds) return false
        val am = ctx.getSystemService(Context.AUDIO_SERVICE) as? AudioManager ?: return false
        return am.ringerMode != AudioManager.RINGER_MODE_SILENT
    }

    private fun play(ctx: Context, samples: ShortArray) {
        if (!allowed(ctx)) return
        executor.execute {
            var track: AudioTrack? = null
            try {
                val minBuf = AudioTrack.getMinBufferSize(
                    RATE,
                    AudioFormat.CHANNEL_OUT_MONO,
                    AudioFormat.ENCODING_PCM_16BIT,
                )
                if (minBuf <= 0) return@execute
                track = AudioTrack.Builder()
                    .setAudioAttributes(
                        AudioAttributes.Builder()
                            .setUsage(AudioAttributes.USAGE_MEDIA)
                            .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
                            .build(),
                    )
                    .setAudioFormat(
                        AudioFormat.Builder()
                            .setEncoding(AudioFormat.ENCODING_PCM_16BIT)
                            .setSampleRate(RATE)
                            .setChannelMask(AudioFormat.CHANNEL_OUT_MONO)
                            .build(),
                    )
                    .setBufferSizeInBytes(maxOf(minBuf, samples.size * 2))
                    .setTransferMode(AudioTrack.MODE_STATIC)
                    .build()
                if (track.state != AudioTrack.STATE_INITIALIZED) return@execute
                track.write(samples, 0, samples.size)
                track.play()
                Thread.sleep((samples.size * 1000L / RATE) + 50L)
            } catch (_: Exception) {
                // звук не критичен — молча пропускаем
            } finally {
                // release именно в finally: раньше прерывание sleep
                // оставляло нативный трек не освобождённым.
                try { track?.stop() } catch (_: Exception) {}
                try { track?.release() } catch (_: Exception) {}
            }
        }
    }

    private fun sine(phase: Double): Short =
        (sin(phase) * Short.MAX_VALUE * 0.3).toInt().toShort()

    /** Мурчание ~1 с: параметры несущей и модуляции задаёт Rust (purr_spec). */
    fun purr(ctx: Context) {
        val spec = RustCore.purrSpec()
        val carrier = spec?.carrierHz?.toDouble() ?: 48.0
        val modHz = spec?.modHz?.toDouble() ?: 23.0
        val modBase = spec?.modBase?.toDouble() ?: 0.6
        val modDepth = spec?.modDepth?.toDouble() ?: 0.4
        val durMs = spec?.durMs?.toInt() ?: 1000
        val n = RATE * durMs / 1000
        val s = ShortArray(n)
        for (i in 0 until n) {
            val t = i.toDouble() / RATE
            val mod = modBase + modDepth * sin(2.0 * Math.PI * modHz * t)
            s[i] = (sin(2.0 * Math.PI * carrier * t) * mod * Short.MAX_VALUE * 0.3).toInt().toShort()
        }
        play(ctx, s)
    }

    /** Победа: восходящие свипы из Rust (chirp_sweeps). Фолбэк — исходные две ноты. */
    fun chirp(ctx: Context) {
        val sweeps = RustCore.chirpSweeps()
        if (sweeps.isEmpty()) {
            chirpFallback(ctx)
            return
        }
        val totalMs = sweeps.maxOf { it.startMs + it.durMs }
        val s = ShortArray(RATE * totalMs.toInt() / 1000)
        for (sw in sweeps) {
            val per = RATE * sw.durMs.toInt() / 1000
            val base = RATE * sw.startMs.toInt() / 1000
            for (i in 0 until per) {
                val idx = base + i
                if (idx >= s.size) break
                val f = sw.startHz.toDouble() + (sw.endHz - sw.startHz).toDouble() * i / per
                s[idx] = sine(2.0 * Math.PI * f * i / RATE)
            }
        }
        play(ctx, s)
    }

    private fun chirpFallback(ctx: Context) {
        val notes = listOf(700.0 to 1050.0, 900.0 to 1400.0)
        val per = RATE * 18 / 100
        val s = ShortArray(per * 2)
        for (k in 0..1) {
            val (f0, f1) = notes[k]
            for (i in 0 until per) {
                val f = f0 + (f1 - f0) * i / per
                s[k * per + i] = sine(2.0 * Math.PI * f * i / RATE)
            }
        }
        play(ctx, s)
    }

    /** Еда: шумовые всплески из Rust (munch_noises) с линейным затуханием. */
    fun munch(ctx: Context) {
        val bursts = RustCore.munchNoises()
        if (bursts.isEmpty()) {
            munchFallback(ctx)
            return
        }
        val totalMs = bursts.maxOf { it.startMs + it.durMs }
        val s = ShortArray(RATE * totalMs.toInt() / 1000)
        for (b in bursts) {
            val rnd = Random(b.seed.toInt())
            val per = RATE * b.durMs.toInt() / 1000
            val base = RATE * b.startMs.toInt() / 1000
            for (i in 0 until per) {
                val idx = base + i
                if (idx >= s.size) break
                val frac = if (per > 0) i.toDouble() / per else 0.0
                val gain = b.gain.toDouble() + (b.endGain - b.gain).toDouble() * frac
                val v = rnd.nextFloat() * 2f - 1f
                s[idx] = (v * Short.MAX_VALUE * gain).toInt().toShort()
            }
        }
        play(ctx, s)
    }

    private fun munchFallback(ctx: Context) {
        val rnd = Random.Default
        val per = RATE * 9 / 100
        val gap = RATE * 5 / 100
        val s = ShortArray((per + gap) * 3)
        for (k in 0..2) {
            val base = k * (per + gap)
            for (i in 0 until per) {
                val decay = 1.0 - i.toDouble() / per
                s[base + i] = (rnd.nextFloat() * 2f - 1f).let { (it * Short.MAX_VALUE * 0.25 * decay).toInt().toShort() }
            }
        }
        play(ctx, s)
    }
}