# SDKWork Models - Vendor & Model Architecture

Generated: 2027-01-02

> 本文件由 `tools/generate-vendor-model-architecture-doc.mjs` 从模型目录生成，请勿手改。
> 口径：模型表仅收录 `shelfState = listed` 的模型；`Context` = `contextTokens / 1000` 向下取整；
> `Pricing` 取 official 侧 `llm_input_token` / `llm_output_token` 单价（缺则 N/A），分时/分档变体不展开；
> `Modalities` 取 `model.capabilities` 原序；`Client APIs` 取该 vendor 各 region 中最强的 `supportStatus`。

## Vendor Summary

| # | Vendor Code | Display Name | Open Source | Protocols | Regions | Client APIs |
|---|-------------|--------------|-------------|-----------|---------|-------------|
| 1 | alibaba | Alibaba Cloud | No | anthropic_messages, openai_compatible, openai_responses, vendor_native | cn, global | CC:partial / CX:convert / GC:convert |
| 2 | anthropic | Anthropic | No | anthropic_messages | global | CC:supported / CX:unsupported / GC:unsupported |
| 3 | baidu | Baidu AI Cloud | No | anthropic_messages, openai_compatible, vendor_native | cn | CC:unsupported / CX:unsupported / GC:unsupported |
| 4 | black_forest_labs | Black Forest Labs | No | vendor_native | global | CC:unsupported / CX:unsupported / GC:unsupported |
| 5 | bytedance | ByteDance | No | anthropic_messages, openai_compatible, openai_responses, vendor_native | cn, global | CC:unsupported / CX:unsupported / GC:unsupported |
| 6 | deepseek | DeepSeek | No | anthropic_messages, openai_compatible, openai_responses | cn, global | CC:convert / CX:convert / GC:convert |
| 7 | elevenlabs | ElevenLabs | No | vendor_native | global | CC:unsupported / CX:unsupported / GC:unsupported |
| 8 | google | Google | No | google_gemini, openai_compatible, vendor_native | global | CC:unsupported / CX:unsupported / GC:supported |
| 9 | kuaishou | Kuaishou | No | vendor_native | cn, global | CC:unsupported / CX:unsupported / GC:unsupported |
| 10 | luma_ai | Luma AI | No | vendor_native | global | CC:unsupported / CX:unsupported / GC:unsupported |
| 11 | meituan | Meituan | Yes | anthropic_messages, openai_compatible | cn | CC:unsupported / CX:unsupported / GC:unsupported |
| 12 | minimax | MiniMax | No | anthropic_messages, openai_compatible, vendor_native | cn, global | CC:unsupported / CX:unsupported / GC:unsupported |
| 13 | moonshot | Moonshot Kimi | No | anthropic_messages, openai_compatible | cn, global | CC:unsupported / CX:unsupported / GC:unsupported |
| 14 | mureka | Mureka | No | vendor_native | global | CC:unsupported / CX:unsupported / GC:unsupported |
| 15 | openai | OpenAI | No | openai_compatible, openai_responses | global | CC:unsupported / CX:supported / GC:unsupported |
| 16 | pixverse | PixVerse | No | vendor_native | cn, global | CC:unsupported / CX:unsupported / GC:unsupported |
| 17 | runway | Runway | No | vendor_native | global | CC:unsupported / CX:unsupported / GC:unsupported |
| 18 | sand_ai | Sand.ai | No | vendor_native | cn, global | CC:unsupported / CX:unsupported / GC:unsupported |
| 19 | stability_ai | Stability AI | No | vendor_native | global | CC:unsupported / CX:unsupported / GC:unsupported |
| 20 | stepfun | StepFun | No | anthropic_messages, openai_compatible, openai_responses, vendor_native | cn | CC:unsupported / CX:unsupported / GC:unsupported |
| 21 | suno | Suno | No | vendor_native | global | CC:unsupported / CX:unsupported / GC:unsupported |
| 22 | tencent | Tencent Cloud | No | anthropic_messages, openai_compatible, vendor_native | cn | CC:unsupported / CX:unsupported / GC:unsupported |
| 23 | typesafe | TypeSafe AI | No | vendor_native | global | CC:unsupported / CX:unsupported / GC:unsupported |
| 24 | vidu | Vidu | No | vendor_native | cn, global | CC:unsupported / CX:unsupported / GC:unsupported |
| 25 | xai | xAI | No | openai_compatible, openai_responses, vendor_native | global | CC:unsupported / CX:unsupported / GC:unsupported |
| 26 | xiaomi | Xiaomi MiMo | Yes | anthropic_messages, openai_compatible | cn, global | CC:convert / CX:convert / GC:convert |
| 27 | zhipu | Zhipu AI | No | anthropic_messages, openai_compatible, vendor_native | cn | CC:unsupported / CX:unsupported / GC:unsupported |

## Model Architecture by Region

### Alibaba Cloud (alibaba)

**Region: CN** (CNY)

| Model ID | Context | Modalities | Pricing (Input/Output) |
|----------|---------|------------|------------------------|
| cosyvoice-v2 | N/A | audio | N/A |
| cosyvoice-v3-flash | N/A | audio | N/A |
| cosyvoice-v3-plus | N/A | audio | N/A |
| cosyvoice-v3.5-flash | N/A | audio | N/A |
| cosyvoice-v3.5-plus | N/A | audio | N/A |
| fun-asr | N/A | audio | N/A |
| happyhorse-1.1-i2v | N/A | video | N/A |
| happyhorse-1.1-r2v | N/A | video | N/A |
| happyhorse-1.1-t2v | N/A | video | N/A |
| happywan | N/A | video | N/A |
| happywan-prime | N/A | video | N/A |
| paraformer-realtime-v2 | N/A | audio | N/A |
| paraformer-v2 | N/A | audio | N/A |
| qwen-audio-3.0-asr-flash | N/A | audio | N/A |
| qwen-audio-3.0-tts-flash | N/A | audio | N/A |
| qwen-audio-3.0-tts-plus | N/A | audio | N/A |
| qwen-audio-3.1-asr-flash | N/A | audio | N/A |
| qwen-audio-3.1-asr-flash-streaming | N/A | audio | N/A |
| qwen-audio-3.1-tts-flash | N/A | audio | N/A |
| qwen-audio-3.1-tts-plus | N/A | audio | N/A |
| qwen-audio-3.1-understanding | 1000K | audio, chat | CNY 6.00 / 2.70 |
| qwen-audio-4-asr | N/A | audio | N/A |
| qwen-audio-4-asr-streaming | N/A | audio | N/A |
| qwen-audio-4-live | 1000K | audio, chat | N/A |
| qwen-audio-4-tts | N/A | audio | N/A |
| qwen-image-2.1-pro | N/A | image | N/A |
| qwen-image-2.1-turbo | N/A | image | N/A |
| qwen-image-3.0 | N/A | image | N/A |
| qwen-image-3.0-pro | N/A | image | N/A |
| qwen-image-3.5 | N/A | image | N/A |
| qwen3-asr-flash | N/A | audio | N/A |
| qwen3-tts-flash | N/A | audio | N/A |
| qwen3.7-plus | 1000K | N/A | CNY 2.00 / 8.00 |
| qwen3.7-text-embedding | N/A | N/A | N/A |
| qwen3.7-text-embedding-flash | N/A | N/A | N/A |
| qwen3.8-2.4t-a95b | 1000K | chat | CNY 12.00 / 36.00 |
| qwen3.8-27b | 1000K | chat | CNY 3.00 / 12.00 |
| qwen3.8-flash | 1000K | chat | CNY 0.80 / 2.70 |
| qwen3.8-livetranslate-flash-realtime | 1000K | audio, chat | N/A |
| qwen3.8-max | 1000K | chat | CNY 12.00 / 36.00 |
| qwen3.8-omni-flash | 1000K | chat | CNY 0.80 / 2.70 |
| qwen3.8-omni-flash-realtime | 1000K | chat | CNY 1.50 / 4.50 |
| qwen4-35b-a3b | 1000K | chat | CNY 0.40 / 2.40 |
| qwen4-max | 1000K | chat | CNY 10.00 / 30.00 |
| sambert-zhichu-v1 | N/A | audio | N/A |
| text-embedding-v4 | N/A | embedding | N/A |
| wan2.6-i2v | N/A | video | N/A |
| wan2.6-image | N/A | image | N/A |
| wan2.6-r2v | N/A | video | N/A |
| wan2.6-t2i | N/A | image | N/A |
| wan2.6-t2v | N/A | video | N/A |
| wan2.7-i2v | N/A | video | N/A |
| wan2.7-image | N/A | image | N/A |
| wan2.7-image-pro | N/A | image | N/A |
| wan2.7-r2v | N/A | video | N/A |
| wan2.7-t2v | N/A | video | N/A |
| wan2.7-videoedit | N/A | video | N/A |
| wan3.0-video | N/A | video | N/A |
| wan3.0-video-prime | N/A | video | N/A |
| z-image-turbo | N/A | image | N/A |

**Region: GLOBAL** (USD)

| Model ID | Context | Modalities | Pricing (Input/Output) |
|----------|---------|------------|------------------------|
| happyhorse-1.1-i2v | N/A | video | N/A |
| happyhorse-1.1-r2v | N/A | video | N/A |
| happyhorse-1.1-t2v | N/A | video | N/A |
| happywan | N/A | video | N/A |
| happywan-prime | N/A | video | N/A |
| happywan-prime-us | N/A | video | N/A |
| qwen-audio-3.1-asr-flash-filetrans | N/A | audio | N/A |
| qwen-audio-3.1-tts-flash | N/A | audio | N/A |
| qwen-image-2.1-pro | N/A | image | N/A |
| qwen-image-2.1-turbo | N/A | image | N/A |
| qwen-image-3.0 | N/A | image | N/A |
| qwen-image-3.0-pro | N/A | image | N/A |
| qwen-image-3.5 | N/A | image | N/A |
| qwen3.7-plus | 1000K | N/A | USD 0.40 / 1.60 |
| qwen3.8-2.4t-a95b | 1000K | chat | USD 2.00 / 6.00 |
| qwen3.8-flash | 1000K | chat | USD 0.15 / 0.47 |
| qwen3.8-max | 1000K | chat | USD 2.00 / 6.00 |
| qwen3.8-omni-flash | 1000K | chat | USD 0.15 / 0.47 |
| qwen4-max | 1000K | chat | USD 1.50 / 4.50 |
| wan2.6-image | N/A | image | N/A |
| wan2.7-i2v | N/A | video | N/A |
| wan2.7-image | N/A | image | N/A |
| wan2.7-image-pro | N/A | image | N/A |
| wan2.7-r2v | N/A | video | N/A |
| wan2.7-t2v | N/A | video | N/A |
| wan2.7-videoedit | N/A | video | N/A |
| wan3.0-video | N/A | video | N/A |
| wan3.0-video-prime | N/A | video | N/A |
| z-image-turbo | N/A | image | N/A |

### Anthropic (anthropic)

**Region: GLOBAL** (USD)

| Model ID | Context | Modalities | Pricing (Input/Output) |
|----------|---------|------------|------------------------|
| claude-fable-5 | 1000K | chat | USD 10.00 / 50.00 |
| claude-fable-5-1 | 1000K | chat | USD 10.00 / 50.00 |
| claude-fable-5-2 | 1000K | chat | USD 8.00 / 40.00 |
| claude-haiku-4-5 | 200K | chat | USD 1.00 / 5.00 |
| claude-haiku-5-5 | 1000K | chat | USD 0.10 / 0.50 |
| claude-mythos-5-1 | 1000K | chat | USD 10.00 / 50.00 |
| claude-mythos-5-2 | 1000K | chat | USD 8.00 / 40.00 |
| claude-opus-4-6 | 1000K | chat | USD 5.00 / 25.00 |
| claude-opus-4-7 | 1000K | chat | USD 5.00 / 25.00 |
| claude-opus-4-8 | 1000K | chat | USD 5.00 / 25.00 |
| claude-opus-5 | 1000K | chat, reasoning | USD 5.00 / 25.00 |
| claude-opus-5-5 | 1000K | chat, reasoning | USD 4.00 / 20.00 |
| claude-opus-5-6 | 1000K | chat, reasoning | USD 4.00 / 20.00 |
| claude-sonnet-4-6 | 1000K | chat | USD 3.00 / 15.00 |
| claude-sonnet-5 | 1000K | chat | USD 2.00 / 10.00 |
| claude-sonnet-5-5 | 1000K | chat | USD 2.00 / 10.00 |
| claude-sonnet-5-6 | 1000K | chat | USD 2.00 / 10.00 |

### Baidu AI Cloud (baidu)

**Region: CN** (CNY)

| Model ID | Context | Modalities | Pricing (Input/Output) |
|----------|---------|------------|------------------------|
| ernie-5.1 | 128K | chat | CNY 4.00 / 18.00 |
| musesteamer-air-image | N/A | image | N/A |

### Black Forest Labs (black_forest_labs)

**Region: GLOBAL** (USD)

| Model ID | Context | Modalities | Pricing (Input/Output) |
|----------|---------|------------|------------------------|
| flux-2-flex | N/A | image | N/A |
| flux-2-klein-4b | N/A | image | N/A |
| flux-2-klein-9b | N/A | image | N/A |
| flux-2-max | N/A | image | N/A |
| flux-2-pro | N/A | image | N/A |
| flux-3 | N/A | image, video, audio | N/A |
| flux-3-image | N/A | image | N/A |
| flux-3-image-klein | N/A | image | N/A |
| flux-3.1-image | N/A | image | N/A |
| flux-3.1-video | N/A | video | N/A |
| flux-kontext-max | N/A | image | N/A |
| flux-kontext-pro | N/A | image | N/A |
| flux-pro-1.0-fill | N/A | image | N/A |
| flux-pro-1.1 | N/A | image | N/A |
| flux-pro-1.1-raw | N/A | image | N/A |
| flux-pro-1.1-ultra | N/A | image | N/A |

### ByteDance (bytedance)

**Region: CN** (CNY)

| Model ID | Context | Modalities | Pricing (Input/Output) |
|----------|---------|------------|------------------------|
| doubao-embedding-vision-251215 | N/A | embedding | N/A |
| doubao-seed-2-1-lite-260915 | 1048K | chat, reasoning | CNY 0.80 / 2.70 |
| doubao-seed-2-1-pro-260628 | 256K | chat, reasoning | CNY 6.00 / 30.00 |
| doubao-seed-2-1-pro-260915 | 1048K | chat, reasoning | CNY 6.00 / 30.00 |
| doubao-seed-2-1-turbo-260628 | 256K | chat, reasoning | CNY 3.00 / 15.00 |
| doubao-seed-2-2-turbo-261215 | 1048K | chat, reasoning | CNY 3.00 / 15.00 |
| doubao-seed-audio-1-5-261128 | N/A | audio, sfx, music | N/A |
| doubao-seed-character-251128 | 131K | chat | CNY 0.80 / 2.00 |
| doubao-seed-character-260628 | 131K | chat, reasoning | CNY 0.80 / 2.00 |
| doubao-seed-evolving | 1048K | chat, reasoning | CNY 3.00 / 15.00 |
| doubao-seed-translation-250915 | 4K | chat | CNY 1.20 / 3.60 |
| doubao-seedance-2-0-260128 | N/A | video | N/A |
| doubao-seedance-2-0-fast-260128 | N/A | video | N/A |
| doubao-seedance-2-0-mini-260615 | N/A | video | N/A |
| doubao-seedance-2-5-260628 | N/A | video | N/A |
| doubao-seedance-2-5-flash-261115 | N/A | video | N/A |
| doubao-seedance-2-6-261215 | N/A | video | N/A |
| doubao-seedream-4-0-260415 | N/A | image | N/A |
| doubao-seedream-5-0-flash-260915 | N/A | image | N/A |
| doubao-seedream-5-0-pro-260628 | N/A | image | N/A |
| doubao-seedream-5-5-261028 | N/A | image | N/A |
| seed-asr-2.0 | N/A | audio | N/A |
| seed-audio-1.0 | N/A | audio, sfx, music | N/A |
| seed-music-gensong-v4 | N/A | music | N/A |
| seed-tts-2.0-expressive | N/A | audio | N/A |
| seed-tts-2.0-standard | N/A | audio | N/A |

**Region: GLOBAL** (USD)

| Model ID | Context | Modalities | Pricing (Input/Output) |
|----------|---------|------------|------------------------|
| dola-seed-2-1-turbo-260628 | 262K | chat, reasoning | USD 0.50 / 2.50 |
| dreamina-seedance-2-0-260128 | N/A | video | N/A |
| dreamina-seedance-2-0-fast-260128 | N/A | video | N/A |
| dreamina-seedance-2-0-mini-260615 | N/A | video | N/A |
| dreamina-seedance-2-5-260628 | N/A | video | N/A |
| dreamina-seedance-2-5-flash-261115 | N/A | video | N/A |

### DeepSeek (deepseek)

**Region: CN** (CNY)

| Model ID | Context | Modalities | Pricing (Input/Output) |
|----------|---------|------------|------------------------|
| deepseek-asr | N/A | audio | N/A |
| deepseek-flash | 1048K | chat | CNY 1.00 / 4.00 |
| deepseek-ocr | N/A | chat | N/A |
| deepseek-tts | N/A | audio | N/A |
| deepseek-v4-pro | 1048K | chat | CNY 4.50 / 13.50 |
| web_tools | N/A | tool | N/A |

**Region: GLOBAL** (USD)

| Model ID | Context | Modalities | Pricing (Input/Output) |
|----------|---------|------------|------------------------|
| deepseek-asr | N/A | audio | N/A |
| deepseek-flash | 1048K | chat | USD 0.15 / 0.60 |
| deepseek-ocr | N/A | chat | N/A |
| deepseek-tts | N/A | audio | N/A |
| deepseek-v4-pro | 1048K | chat | USD 0.66 / 1.98 |
| web_tools | N/A | tool | N/A |

### ElevenLabs (elevenlabs)

**Region: GLOBAL** (USD)

| Model ID | Context | Modalities | Pricing (Input/Output) |
|----------|---------|------------|------------------------|
| dubbing_v2.5 | N/A | audio | N/A |
| eleven_flash_v2 | N/A | audio | N/A |
| eleven_flash_v2_5 | N/A | audio | N/A |
| eleven_lipsync_v1 | N/A | video, audio | N/A |
| eleven_multilingual_v2 | N/A | audio | N/A |
| eleven_realtime_v1_max | N/A | audio | USD 1.80 / 9.00 |
| eleven_realtime_v1_mini | N/A | audio | USD 0.20 / 6.00 |
| eleven_text_to_sound_v2 | N/A | sfx | N/A |
| eleven_text_to_sound_v3 | N/A | sfx | N/A |
| eleven_v3 | N/A | audio | N/A |
| eleven_v3_conversational | N/A | audio | N/A |
| eleven_v4 | N/A | audio | N/A |
| eleven_v4_turbo | N/A | audio | N/A |
| eleven_voice_changer_v2 | N/A | audio | N/A |
| music_v2 | N/A | music | N/A |
| music_v2_5 | N/A | music | N/A |
| scribe_v2 | N/A | audio | N/A |
| scribe_v2_medical | N/A | audio | N/A |
| scribe_v2_realtime | N/A | audio | N/A |
| scribe_v3 | N/A | audio | N/A |
| scribe_v3_live | N/A | audio | N/A |

### Google (google)

**Region: GLOBAL** (USD)

| Model ID | Context | Modalities | Pricing (Input/Output) |
|----------|---------|------------|------------------------|
| gemini-3-pro-image | 32K | image | USD 2.00 / 12.00 |
| gemini-3.1-flash-image | 32K | image | USD 0.50 / 3.00 |
| gemini-3.1-flash-lite | 1048K | chat | USD 0.25 / 1.50 |
| gemini-3.1-flash-lite-image | N/A | image | USD 0.25 / 1.50 |
| gemini-3.5-flash-lite | 1048K | chat | USD 0.30 / 2.50 |
| gemini-3.5-live-translate-preview | N/A | audio | N/A |
| gemini-3.5-transcribe | N/A | audio | N/A |
| gemini-3.5-transcribe-live | N/A | audio | N/A |
| gemini-3.8-flash | 1048K | chat | USD 0.75 / 3.75 |
| gemini-3.8-flash-lite-tts | 8K | audio | N/A |
| gemini-3.8-flash-tts | 8K | audio | N/A |
| gemini-3.8-live | N/A | chat, audio | USD 0.75 / 4.50 |
| gemini-3.8-live-extended-thinking | N/A | chat, audio | USD 0.75 / 4.50 |
| gemini-4-carbon | 1048K | chat | USD 2.00 / 10.00 |
| gemini-4-hydrogen | 1048K | chat | USD 1.50 / 7.50 |
| gemini-4-live | 131K | chat, audio | USD 0.75 / 4.50 |
| gemini-4-live-translate | 16K | audio | N/A |
| gemini-4-neon | 1048K | chat | USD 3.00 / 15.00 |
| gemini-decision-1 | N/A | decision | N/A |
| gemini-decision-2 | N/A | decision | N/A |
| gemini-embedding-001 | 2K | embedding | N/A |
| gemini-embedding-2 | 8K | embedding | N/A |
| gemini-helium | 1048K | chat, reasoning | USD 1.50 / 7.50 |
| gemini-live-1 | 131K | chat, audio | USD 0.75 / 4.50 |
| gemini-live-duplex-1 | N/A | audio | USD 1.50 / 7.50 |
| gemini-nano-banana-2.1 | 131K | image | USD 1.50 / 7.50 |
| gemini-nano-banana-3 | 131K | image | USD 1.50 / 7.50 |
| gemini-omni-1.2-flash | N/A | video | USD 1.50 / 9.00 |
| gemini-robotics-er-2-preview | N/A | N/A | USD 1.00 / 5.00 |
| gemini-robotics-er-2-streaming-preview | N/A | N/A | USD 1.00 / 5.00 |
| gemini-transcribe-1 | N/A | audio | N/A |
| gemini-transcribe-live-1 | N/A | audio | N/A |
| genie-4 | N/A | video, audio | USD 1.50 / 9.00 |
| lyria-3-clip-preview | N/A | music | N/A |
| lyria-3-pro-preview | N/A | music | N/A |
| lyria-3.5 | N/A | music | N/A |
| lyria-4 | N/A | music | N/A |

### Kuaishou (kuaishou)

**Region: CN** (CNY)

| Model ID | Context | Modalities | Pricing (Input/Output) |
|----------|---------|------------|------------------------|
| kling-3.0-turbo | N/A | video | N/A |
| kling-4.0 | N/A | video | N/A |
| kling-4.0-flash | N/A | video | N/A |
| kling-4.5-preview | N/A | video | N/A |
| kling-ai-avatar-v2 | N/A | video | N/A |
| kling-image-3.0 | N/A | image | N/A |
| kling-image-3.0-omni | N/A | image | N/A |
| kling-image-o1 | N/A | image | N/A |
| kling-sound-t2a | N/A | sfx | N/A |
| kling-sound-v2a | N/A | sfx | N/A |
| kling-v2-1 | N/A | image | N/A |
| kling-v2-5-turbo | N/A | video | N/A |
| kling-v2-6 | N/A | video | N/A |
| kling-v3 | N/A | video | N/A |
| kling-v3-omni | N/A | video | N/A |
| kling-video-o1 | N/A | video | N/A |

**Region: GLOBAL** (USD)

| Model ID | Context | Modalities | Pricing (Input/Output) |
|----------|---------|------------|------------------------|
| kling-3.0-turbo | N/A | video | N/A |
| kling-4.0 | N/A | video | N/A |
| kling-4.0-flash | N/A | video | N/A |
| kling-4.5-preview | N/A | video | N/A |
| kling-ai-avatar-v2 | N/A | video | N/A |
| kling-image-3.0 | N/A | image | N/A |
| kling-image-3.0-omni | N/A | image | N/A |
| kling-image-o1 | N/A | image | N/A |
| kling-sound-t2a | N/A | sfx | N/A |
| kling-sound-v2a | N/A | sfx | N/A |
| kling-v2-1 | N/A | image | N/A |
| kling-v2-5-turbo | N/A | video | N/A |
| kling-v2-6 | N/A | video | N/A |
| kling-v3 | N/A | video | N/A |
| kling-v3-omni | N/A | video | N/A |
| kling-video-o1 | N/A | video | N/A |

### Luma AI (luma_ai)

**Region: GLOBAL** (USD)

| Model ID | Context | Modalities | Pricing (Input/Output) |
|----------|---------|------------|------------------------|
| ray-3.2 | N/A | video | N/A |
| uni-1 | N/A | image | N/A |
| uni-1-max | N/A | image | N/A |

### Meituan (meituan)

**Region: CN** (CNY)

| Model ID | Context | Modalities | Pricing (Input/Output) |
|----------|---------|------------|------------------------|
| longcat-2.5 | 1048K | chat, reasoning | CNY 2.00 / 8.00 |

### MiniMax (minimax)

**Region: CN** (CNY)

| Model ID | Context | Modalities | Pricing (Input/Output) |
|----------|---------|------------|------------------------|
| asr-1.0 | N/A | audio | N/A |
| hailuo-02 | N/A | video | N/A |
| hailuo-2.3 | N/A | video | N/A |
| hailuo-2.3-fast | N/A | video | N/A |
| image-01 | N/A | image | N/A |
| image-01-live | N/A | image | N/A |
| MiniMax-H3 | N/A | video | N/A |
| MiniMax-H3-Context-IR | N/A | chat, video | CNY 5.80 / 23.00 |
| MiniMax-H3-Highspeed | N/A | video | N/A |
| MiniMax-H3-Image | N/A | image | N/A |
| MiniMax-H3-Image-Highspeed | N/A | image | N/A |
| MiniMax-H3-Lite | N/A | video | N/A |
| MiniMax-H3-Max | N/A | video | N/A |
| MiniMax-H3-Regeneration | N/A | video | N/A |
| MiniMax-M3 | 1000K | chat, code | CNY 2.10 / 8.40 |
| MiniMax-M3.1-Flash | 1000K | chat, code | CNY 1.00 / 4.00 |
| MiniMax-M4 | 1000K | chat, code | CNY 5.00 / 20.00 |
| MiniMax-M4-Highspeed | 1000K | chat, code | CNY 10.00 / 40.00 |
| speech-02-hd | N/A | audio | N/A |
| speech-02-turbo | N/A | audio | N/A |
| speech-2.6-hd | N/A | audio | N/A |
| speech-2.6-turbo | N/A | audio | N/A |
| speech-2.8-hd | N/A | audio | N/A |
| speech-2.8-turbo | N/A | audio | N/A |

**Region: GLOBAL** (USD)

| Model ID | Context | Modalities | Pricing (Input/Output) |
|----------|---------|------------|------------------------|
| asr-1.0 | N/A | audio | N/A |
| hailuo-02 | N/A | video | N/A |
| hailuo-2.3 | N/A | video | N/A |
| hailuo-2.3-fast | N/A | video | N/A |
| image-01 | N/A | image | N/A |
| image-01-live | N/A | image | N/A |
| MiniMax-H3 | N/A | video | N/A |
| MiniMax-H3-Context-IR | N/A | chat, video | USD 0.90 / 3.60 |
| MiniMax-H3-Highspeed | N/A | video | N/A |
| MiniMax-H3-Image | N/A | image | N/A |
| MiniMax-H3-Image-Highspeed | N/A | image | N/A |
| MiniMax-H3-Lite | N/A | video | N/A |
| MiniMax-H3-Max | N/A | video | N/A |
| MiniMax-H3-Regeneration | N/A | video | N/A |
| MiniMax-M3 | 1000K | chat, code | USD 0.30 / 1.20 |
| MiniMax-M3.1-Flash | 1000K | chat, code | USD 0.15 / 0.60 |
| MiniMax-M4 | 1000K | chat, code | USD 0.80 / 3.10 |
| MiniMax-M4-Highspeed | 1000K | chat, code | USD 1.60 / 6.20 |
| speech-02-hd | N/A | audio | N/A |
| speech-02-turbo | N/A | audio | N/A |
| speech-2.6-hd | N/A | audio | N/A |
| speech-2.6-turbo | N/A | audio | N/A |
| speech-2.8-hd | N/A | audio | N/A |
| speech-2.8-turbo | N/A | audio | N/A |

### Moonshot Kimi (moonshot)

**Region: CN** (CNY)

| Model ID | Context | Modalities | Pricing (Input/Output) |
|----------|---------|------------|------------------------|
| kimi-k3.1-pro | 1048K | chat | CNY 13.00 / 68.00 |
| kimi-k3.1-pro-highspeed | 1048K | chat | CNY 26.00 / 136.00 |
| kimi-k3.2-flash | 1048K | chat | CNY 2.00 / 8.00 |

**Region: GLOBAL** (USD)

| Model ID | Context | Modalities | Pricing (Input/Output) |
|----------|---------|------------|------------------------|
| kimi-k3.1-pro | 1048K | chat | USD 2.00 / 10.00 |
| kimi-k3.1-pro-highspeed | 1048K | chat | USD 4.00 / 20.00 |
| kimi-k3.2-flash | 1048K | chat | USD 0.30 / 1.20 |

### Mureka (mureka)

**Region: GLOBAL** (USD)

| Model ID | Context | Modalities | Pricing (Input/Output) |
|----------|---------|------------|------------------------|
| mureka-o2 | N/A | music | N/A |
| mureka-v7.6 | N/A | music | N/A |
| mureka-v8 | N/A | music | N/A |
| mureka-v9 | N/A | music | N/A |
| mureka-v9.5 | N/A | music | N/A |
| mureka-v9.6 | N/A | music | N/A |
| skyaudio | N/A | audio, music | N/A |

### OpenAI (openai)

**Region: GLOBAL** (USD)

| Model ID | Context | Modalities | Pricing (Input/Output) |
|----------|---------|------------|------------------------|
| chat-latest | 400K | chat | USD 5.00 / 30.00 |
| gpt-4o-mini-transcribe | 16K | audio | USD 1.25 / 5.00 |
| gpt-4o-mini-tts | N/A | audio | N/A |
| gpt-4o-transcribe | 16K | audio | USD 2.50 / 10.00 |
| gpt-4o-transcribe-diarize | 16K | audio | USD 2.50 / 10.00 |
| gpt-5.2-pro | 400K | chat, reasoning | USD 21.00 / 168.00 |
| gpt-5.6-cyber | 400K | chat | USD 12.50 / 75.00 |
| gpt-6-astra | 1050K | chat | USD 10.00 / 50.00 |
| gpt-6-astra-healthcare | 1050K | chat | USD 10.00 / 50.00 |
| gpt-6-astra-law | 1050K | chat | USD 10.00 / 50.00 |
| gpt-6-cyber | 1050K | chat | USD 20.00 / 100.00 |
| gpt-6-luna | 1050K | chat | USD 0.10 / 0.50 |
| gpt-6-luna-healthcare | 1050K | chat | USD 0.10 / 0.50 |
| gpt-6.1-sol | 1050K | chat | USD 2.00 / 10.00 |
| gpt-6.1-sol-healthcare | 1050K | chat | USD 2.00 / 10.00 |
| gpt-6.1-terra | 1050K | chat | USD 1.00 / 5.00 |
| gpt-6.1-terra-healthcare | 1050K | chat | USD 1.00 / 5.00 |
| gpt-6.2-astra | 1050K | chat | USD 8.00 / 40.00 |
| gpt-6.2-astra-healthcare | 1050K | chat | USD 8.00 / 40.00 |
| gpt-6.2-astra-law | 1050K | chat | USD 8.00 / 40.00 |
| gpt-6.2-cyber | 1050K | chat | USD 40.00 / 200.00 |
| gpt-6.2-sol | 1050K | chat | USD 2.00 / 10.00 |
| gpt-6.2-sol-healthcare | 1050K | chat | USD 2.00 / 10.00 |
| gpt-6.3-astra | 1050K | chat | USD 8.00 / 40.00 |
| gpt-6.3-astra-healthcare | 1050K | chat | USD 8.00 / 40.00 |
| gpt-6.3-astra-law | 1050K | chat | USD 8.00 / 40.00 |
| gpt-audio-1.5 | 128K | audio, chat | USD 2.50 / 10.00 |
| gpt-image-2.5-flare | N/A | image | N/A |
| gpt-image-2.5-sunburst | N/A | image | N/A |
| gpt-image-2.6-flare | N/A | image | N/A |
| gpt-image-2.6-sunburst | N/A | image | N/A |
| gpt-live-1.1 | N/A | audio, chat | N/A |
| gpt-live-1.2 | N/A | audio, chat | N/A |
| gpt-live-transcribe | N/A | audio | N/A |
| gpt-realtime-1.5 | 32K | chat, audio | USD 4.00 / 16.00 |
| gpt-realtime-2.1 | 128K | chat, audio | USD 4.00 / 24.00 |
| gpt-realtime-2.1-mini | 128K | chat, audio | USD 0.60 / 2.40 |
| gpt-realtime-mini | 32K | audio | USD 0.60 / 2.40 |
| gpt-realtime-translate | 16K | audio | USD 4.00 / 16.00 |
| gpt-realtime-whisper | 16K | audio | USD 3.00 / 12.00 |
| gpt-transcribe | N/A | audio | N/A |
| omni-moderation-latest | N/A | tool | N/A |
| text-embedding-3-large | N/A | embedding | N/A |
| text-embedding-3-small | N/A | embedding | N/A |
| text-embedding-ada-002 | N/A | embedding | N/A |
| vector-stores | N/A | tool | N/A |
| whisper-1 | N/A | audio | N/A |

### PixVerse (pixverse)

**Region: CN** (CNY)

| Model ID | Context | Modalities | Pricing (Input/Output) |
|----------|---------|------------|------------------------|
| pixverse-c1-t2v | N/A | video | N/A |
| pixverse-v6-max-t2v | N/A | video | N/A |
| pixverse-v6-t2v | N/A | video | N/A |
| pixverse-v7-t2v | N/A | video | N/A |

**Region: GLOBAL** (USD)

| Model ID | Context | Modalities | Pricing (Input/Output) |
|----------|---------|------------|------------------------|
| pixverse-c1 | N/A | video, audio | N/A |
| pixverse-v5 | N/A | video | N/A |
| pixverse-v5.5 | N/A | video, audio | N/A |
| pixverse-v5.6 | N/A | video, audio | N/A |
| pixverse-v6 | N/A | video | N/A |
| pixverse-v6-max | N/A | video, audio | N/A |
| pixverse-v7 | N/A | video | N/A |

### Runway (runway)

**Region: GLOBAL** (USD)

| Model ID | Context | Modalities | Pricing (Input/Output) |
|----------|---------|------------|------------------------|
| ace_music_v1 | N/A | music | N/A |
| act_two | N/A | video | N/A |
| ad_localization | N/A | image | N/A |
| aleph2 | N/A | video | N/A |
| bria_fibo_1_5 | N/A | image | N/A |
| bria_fibo_edit_1_5 | N/A | image | N/A |
| eleven_multilingual_v2 | N/A | audio | N/A |
| eleven_music_v2_5 | N/A | music | N/A |
| eleven_text_to_sound_v2 | N/A | sfx | N/A |
| eleven_v3 | N/A | audio | N/A |
| eleven_v4 | N/A | audio | N/A |
| eleven_v4_turbo | N/A | audio | N/A |
| enhance_frame_rate | N/A | video | N/A |
| fish_drama_3 | N/A | audio | N/A |
| fish_s2_1_pro | N/A | audio | N/A |
| gemini_2.5_flash | N/A | image | N/A |
| gemini_image3_pro | N/A | image | N/A |
| gemini_image3.1_flash | N/A | image | N/A |
| gemini_image3.1_flash_lite | N/A | image | N/A |
| gemini_omni_flash | N/A | video | N/A |
| gemini_omni_flash_1.1 | N/A | video | N/A |
| gemini_omni_flash_1.2 | N/A | video | N/A |
| gen4_image | N/A | image | N/A |
| gen4_image_turbo | N/A | image | N/A |
| gen4_turbo | N/A | video | N/A |
| gen4.5 | N/A | video | N/A |
| gpt_image_2 | N/A | image | N/A |
| gpt_image_2_5_flare | N/A | image | N/A |
| gpt_image_2_5_sunburst | N/A | image | N/A |
| gpt_image_2_6_flare | N/A | image | N/A |
| gpt_image_2_6_sunburst | N/A | image | N/A |
| grok_imagine_1_5 | N/A | video | N/A |
| grok_imagine_1_5_lite | N/A | video | N/A |
| grok_imagine_image_2 | N/A | image | N/A |
| gwm1_avatars | N/A | video, audio | N/A |
| h3_max | N/A | video | N/A |
| hailuo3 | N/A | video | N/A |
| happyhorse_1_0 | N/A | video | N/A |
| happywan | N/A | video | N/A |
| happywan_prime | N/A | video | N/A |
| ideogram_4_0 | N/A | image | N/A |
| ideogram_4_5 | N/A | image | N/A |
| ideogram_vector | N/A | image | N/A |
| kling_4 | N/A | video | N/A |
| kling_4_5 | N/A | video | N/A |
| kling_4_flash | N/A | video | N/A |
| kling2.5_turbo_pro | N/A | video | N/A |
| kling3.0_4k | N/A | video | N/A |
| kling3.0_pro | N/A | video | N/A |
| kling3.0_standard | N/A | video | N/A |
| klingO3_4k | N/A | video | N/A |
| klingO3_pro | N/A | video | N/A |
| klingO3_standard | N/A | video | N/A |
| krea_image_3 | N/A | image | N/A |
| magnific_precision_upscaler_v2 | N/A | image | N/A |
| marketing_stock_image | N/A | image | N/A |
| minimax_h3_image | N/A | image | N/A |
| mirelo_sfx_2_0 | N/A | sfx | N/A |
| mirelo_sfx_2_1 | N/A | sfx | N/A |
| multi_shot_video | N/A | video | N/A |
| muse_image | N/A | image | N/A |
| muse_image_2 | N/A | image | N/A |
| muse_video_2 | N/A | video | N/A |
| nano_banana_2.1 | N/A | image | N/A |
| nano_banana_3 | N/A | image | N/A |
| nano_banana_3_layers | N/A | image | N/A |
| nano_banana_3_upscale | N/A | image | N/A |
| pixverse_v7 | N/A | video | N/A |
| product_ad | N/A | video | N/A |
| product_campaign_image | N/A | image | N/A |
| product_swap | N/A | video | N/A |
| product_ugc | N/A | video | N/A |
| ruby | N/A | video | N/A |
| seed_audio | N/A | audio | N/A |
| seedance2 | N/A | video | N/A |
| seedance2_5 | N/A | video | N/A |
| seedance2_5_flash | N/A | video | N/A |
| seedance2_6 | N/A | video | N/A |
| seedance2_fast | N/A | video | N/A |
| seedance2_mini | N/A | video | N/A |
| seedream5_flash | N/A | image | N/A |
| seedream5_lite | N/A | image | N/A |
| seedream5_pro | N/A | image | N/A |
| seedream5_pro_layers | N/A | image | N/A |
| seedream5.5 | N/A | image | N/A |
| seedream5.5_layers | N/A | image | N/A |
| veo3.1 | N/A | video | N/A |
| veo3.1_fast | N/A | video | N/A |
| wan3 | N/A | video | N/A |
| wan3_prime | N/A | video | N/A |

### Sand.ai (sand_ai)

**Region: CN** (CNY)

| Model ID | Context | Modalities | Pricing (Input/Output) |
|----------|---------|------------|------------------------|
| magi-2 | N/A | video, audio | N/A |

**Region: GLOBAL** (USD)

| Model ID | Context | Modalities | Pricing (Input/Output) |
|----------|---------|------------|------------------------|
| magi-2 | N/A | video, audio | N/A |

### Stability AI (stability_ai)

**Region: GLOBAL** (USD)

| Model ID | Context | Modalities | Pricing (Input/Output) |
|----------|---------|------------|------------------------|
| stable-audio-2.5 | N/A | music | N/A |
| stable-audio-3.0 | N/A | music | N/A |

### StepFun (stepfun)

**Region: CN** (CNY)

| Model ID | Context | Modalities | Pricing (Input/Output) |
|----------|---------|------------|------------------------|
| step-1o-audio | N/A | audio | N/A |
| step-1o-turbo-vision | 32K | chat | CNY 2.50 / 8.00 |
| step-3.7-flash | 256K | chat, reasoning | CNY 1.35 / 8.10 |
| step-5 | 1000K | chat, reasoning | CNY 7.00 / 20.00 |
| step-5-preview | 1000K | chat, reasoning | CNY 7.00 / 20.00 |
| step-asr | N/A | audio | N/A |
| step-asr-1.1 | N/A | audio | N/A |
| step-asr-1.1-stream | N/A | audio | N/A |
| step-audio-2 | N/A | audio | N/A |
| step-audio-r1.5 | N/A | audio | N/A |
| step-tts-2 | N/A | audio | N/A |
| step-tts-mini | N/A | audio | N/A |
| stepaudio-2-asr-pro | N/A | audio | N/A |
| stepaudio-2.5-asr | N/A | audio | N/A |
| stepaudio-2.5-asr-stream | N/A | audio | N/A |
| stepaudio-2.5-chat | N/A | audio | N/A |
| stepaudio-2.5-realtime | N/A | audio, streaming | N/A |
| stepaudio-2.5-tts | N/A | audio | N/A |
| stepaudio-3-asr | N/A | audio | N/A |
| stepaudio-3-asr-max | N/A | audio | N/A |
| stepaudio-3-chat | N/A | audio | N/A |
| stepaudio-3-gen | N/A | audio | N/A |
| stepaudio-3-music | N/A | music | N/A |
| stepaudio-3-realtime | N/A | audio, streaming | N/A |
| stepaudio-3-tts | N/A | audio | N/A |

### Suno (suno)

**Region: GLOBAL** (USD)

| Model ID | Context | Modalities | Pricing (Input/Output) |
|----------|---------|------------|------------------------|

### Tencent Cloud (tencent)

**Region: CN** (CNY)

| Model ID | Context | Modalities | Pricing (Input/Output) |
|----------|---------|------------|------------------------|
| hunyuan-role-latest | N/A | chat | CNY 2.40 / 9.60 |
| hy-asr-3.0 | N/A | audio | N/A |
| hy-asr-3.0-preview | N/A | audio | N/A |
| hy-image-v3.5 | N/A | image | N/A |
| hy-image-v3.5-preview | N/A | image | N/A |
| hy-mt2-lite | 8K | chat | CNY 0.30 / 1.20 |
| hy-mt2-plus | 8K | chat | CNY 0.50 / 2.00 |
| hy-mt2-pro | 8K | chat | CNY 0.50 / 2.00 |
| hy-mt3-lite | 8K | chat | CNY 0.30 / 1.20 |
| hy-mt3-plus | 8K | chat | CNY 0.50 / 2.00 |
| hy-mt3-pro | 8K | chat | CNY 0.50 / 2.00 |
| hy-role | 32K | chat | CNY 2.40 / 9.60 |
| hy-role-latest | 32K | chat | CNY 2.40 / 9.60 |
| hy-simulmt | N/A | audio | N/A |
| hy4 | 1000K | chat | CNY 6.00 / 18.00 |
| hy4-flash | 1000K | chat | CNY 0.50 / 2.00 |
| tenlai-asr-v1.0 | N/A | audio | N/A |
| tenlai-simulmt | N/A | audio | N/A |
| tenlai-tts-v1.0 | N/A | audio | N/A |

### TypeSafe AI (typesafe)

**Region: GLOBAL** (USD)

| Model ID | Context | Modalities | Pricing (Input/Output) |
|----------|---------|------------|------------------------|
| jev-1.13.0 | 65K | decision | N/A |
| jev-1.14.0 | 65K | decision | N/A |
| jev-1.16.0 | 65K | decision | N/A |
| jev-latest | 65K | decision | N/A |
| jev-preview | 65K | decision | N/A |

### Vidu (vidu)

**Region: CN** (CNY)

| Model ID | Context | Modalities | Pricing (Input/Output) |
|----------|---------|------------|------------------------|
| audio1.0-text2audio | N/A | sfx | N/A |
| audio1.0-timing2audio | N/A | sfx | N/A |
| viduq1 | N/A | image | N/A |
| viduq2 | N/A | image | N/A |
| viduq3 | N/A | video, audio | N/A |
| viduq3-mix | N/A | video | N/A |
| viduq3-pro | N/A | video | N/A |
| viduq3-pro-fast | N/A | video | N/A |
| viduq3-turbo | N/A | video | N/A |
| viduq4-preview | N/A | video, audio | N/A |

**Region: GLOBAL** (USD)

| Model ID | Context | Modalities | Pricing (Input/Output) |
|----------|---------|------------|------------------------|
| audio1.0-text2audio | N/A | sfx | N/A |
| audio1.0-timing2audio | N/A | sfx | N/A |
| viduq1 | N/A | image | N/A |
| viduq2 | N/A | image | N/A |
| viduq3 | N/A | video, audio | N/A |
| viduq3-mix | N/A | video | N/A |
| viduq3-pro | N/A | video | N/A |
| viduq3-pro-fast | N/A | video | N/A |
| viduq3-turbo | N/A | video | N/A |
| viduq4-preview | N/A | video, audio | N/A |

### xAI (xai)

**Region: GLOBAL** (USD)

| Model ID | Context | Modalities | Pricing (Input/Output) |
|----------|---------|------------|------------------------|
| grok-4.20-0309-non-reasoning | 1000K | chat | USD 1.25 / 2.50 |
| grok-4.20-0309-reasoning | 1000K | chat, reasoning | USD 1.25 / 2.50 |
| grok-4.20-multi-agent-0309 | 1000K | chat, reasoning | USD 1.25 / 2.50 |
| grok-4.7 | 500K | chat, reasoning | USD 2.00 / 6.00 |
| grok-5-beta | 576K | chat, reasoning | USD 1.00 / 3.00 |
| grok-imagine-image | N/A | image | N/A |
| grok-imagine-image-2.0 | N/A | image | N/A |
| grok-imagine-video | N/A | video | N/A |
| grok-imagine-video-1.5 | N/A | video | N/A |
| grok-imagine-video-1.5-lite | N/A | video | N/A |
| grok-voice-3.0 | N/A | audio, streaming | N/A |

### Xiaomi MiMo (xiaomi)

**Region: CN** (CNY)

| Model ID | Context | Modalities | Pricing (Input/Output) |
|----------|---------|------------|------------------------|
| mimo-v2.5-asr | 8K | audio | N/A |
| mimo-v2.6-flash | 1048K | chat, image, audio, video | CNY 1.00 / 2.00 |
| mimo-v2.6-pro | 1048K | chat | CNY 3.00 / 6.00 |
| mimo-v2.6-pro-ultraspeed | 1048K | chat | CNY 30.00 / 60.00 |

**Region: GLOBAL** (USD)

| Model ID | Context | Modalities | Pricing (Input/Output) |
|----------|---------|------------|------------------------|
| mimo-v2.5-asr | 8K | audio | N/A |
| mimo-v2.6-flash | 1048K | chat, image, audio, video | USD 0.14 / 0.28 |
| mimo-v2.6-pro | 1048K | chat | USD 0.43 / 0.87 |
| mimo-v2.6-pro-ultraspeed | 1048K | chat | USD 4.35 / 8.70 |

### Zhipu AI (zhipu)

**Region: CN** (CNY)

| Model ID | Context | Modalities | Pricing (Input/Output) |
|----------|---------|------------|------------------------|
| cogvideox-2 | N/A | video | N/A |
| cogvideox-3 | N/A | video | N/A |
| cogvideox-flash | N/A | video | N/A |
| cogview-3-flash | N/A | image | N/A |
| cogview-4-250304 | N/A | image | N/A |
| embedding-2 | 8K | embedding | N/A |
| embedding-3 | 8K | embedding | N/A |
| glm-4-voice | 8K | audio, chat | N/A |
| glm-4.7 | 200K | chat | CNY 4.00 / 16.00 |
| glm-4.7-flash | 200K | chat | CNY 0.00 / 0.00 |
| glm-4.7-flashx | 200K | chat | CNY 0.50 / 3.00 |
| glm-5.3 | 1000K | chat | CNY 8.00 / 28.00 |
| glm-5.3-flash | 1000K | chat | CNY 0.80 / 2.80 |
| glm-5.3-flashx | 1000K | chat | CNY 2.00 / 7.00 |
| glm-5.4 | 1000K | chat | CNY 8.00 / 28.00 |
| glm-5v-turbo | 200K | chat, reasoning | CNY 5.00 / 22.00 |
| glm-asr-2512 | N/A | audio | N/A |
| glm-image | N/A | image | N/A |
| glm-ocr | 32K | chat | CNY 0.20 / 0.20 |
| glm-realtime-air | N/A | audio, video, streaming | N/A |
| glm-realtime-flash | N/A | audio, video, streaming | N/A |
| glm-tts | N/A | audio | N/A |
| glm-tts-clone | N/A | audio | N/A |
| vidu2-image | N/A | video | N/A |
| vidu2-reference | N/A | video | N/A |
| vidu2-start-end | N/A | video | N/A |
| viduq1-image | N/A | video | N/A |
| viduq1-start-end | N/A | video | N/A |
| viduq1-text | N/A | video | N/A |

## Statistics Summary

### Vendor Count by Region

| Region | Vendors | Models | Pricing Files |
|--------|---------|--------|---------------|
| CN | 15 | 311 | 298 |
| GLOBAL | 22 | 509 | 490 |

### Client API Support

| API | Supported | Partial | Convert | Unsupported |
|-----|-----------|---------|---------|-------------|
| claude_code | 1 | 1 | 2 | 23 |
| codex | 1 | 0 | 3 | 23 |
| gemini_cli | 1 | 0 | 3 | 23 |

### Protocol Support

| Protocol | Vendors |
|----------|---------|
| vendor_native | 21 |
| openai_compatible | 14 |
| anthropic_messages | 12 |
| openai_responses | 6 |
| google_gemini | 1 |

### Capability Support

| Capability | Vendors |
|------------|---------|
| chat | 15 |
| video | 15 |
| audio | 13 |
| image | 13 |
| reasoning | 10 |
| music | 8 |
| embedding | 4 |
| sfx | 4 |
| streaming | 3 |
| code | 2 |
| decision | 2 |
| tool | 2 |
