# Patch Hugging Face AutoModel / AutoConfig register to permit exist_ok=True
from transformers.models.auto.auto_factory import _BaseAutoModelClass
from transformers.models.auto.configuration_auto import AutoConfig

if not getattr(_BaseAutoModelClass, "_patched_for_vibevoice", False):
    _orig_model_reg = _BaseAutoModelClass.register
    @classmethod
    def _safe_model_reg(cls, config_class, model_class, exist_ok=False):
        _orig_model_reg.__func__(cls, config_class, model_class, exist_ok=True)
    _BaseAutoModelClass.register = _safe_model_reg
    _BaseAutoModelClass._patched_for_vibevoice = True

if not getattr(AutoConfig, "_patched_for_vibevoice", False):
    _orig_conf_reg = AutoConfig.register
    @classmethod
    def _safe_conf_reg(cls, key, value, exist_ok=False):
        _orig_conf_reg.__func__(cls, key, value, exist_ok=True)
    AutoConfig.register = _safe_conf_reg
    AutoConfig._patched_for_vibevoice = True

from vibevoice.modular import (
    VibeVoiceStreamingForConditionalGenerationInference,
    VibeVoiceStreamingConfig,
)
from vibevoice.processor import (
    VibeVoiceStreamingProcessor,
    VibeVoiceTokenizerProcessor,
)

__all__ = [
    "VibeVoiceStreamingForConditionalGenerationInference",
    "VibeVoiceStreamingConfig",
    "VibeVoiceStreamingProcessor",
    "VibeVoiceTokenizerProcessor",
]