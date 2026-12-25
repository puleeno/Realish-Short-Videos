# Hướng Dẫn Phát Triển, Ứng Dụng & Mở Rộng Hệ Thống AI Cho Realish

> Tài liệu từ cơ bản đến chuyên sâu về cách tích hợp model AI, điều hướng multi-agent, luồng xử lý dữ liệu và mở rộng tính năng AI trong **Realish** (lấy cảm hứng từ kiến trúc `freebuff-main`).

---

## Mục Lục
1. [Tổng quan kiến trúc AI trong Realish](#1-tổng-quan-kiến-trúc-ai-trong-realish)
2. [Cơ bản: Cách tích hợp & sử dụng Model AI (`AiProvider`)](#2-cơ-bản-cách-tích-hợp--sử-dụng-model-ai-aiprovider)
3. [Trung cấp: Phân vai Model & Điều hướng (`ModelRole` & `ModelRegistry`)](#3-trung-cấp-phân-vai-model--điều-hướng-modelrole--modelregistry)
4. [Chuyên sâu: Kiến trúc Multi-Agent & Luồng chạy (`AgentOrchestrator`)](#4-chuyên-sâu-kiến-trúc-multi-agent--luồng-chạy-agentorchestrator)
5. [Luồng sử dụng thực tế (End-to-End Flow)](#5-luồng-sử-dụng-thực-tế-end-to-end-flow)
6. [Hướng dẫn mở rộng tính năng AI](#6-hướng-dẫn-mở-rộng-tính-năng-ai)
7. [Best Practices & Tối ưu hiệu năng](#7-best-practices--tối-ưu-hiệu-năng)

---

## 1. Tổng quan kiến trúc AI trong Realish

Hệ thống AI của Realish được chia làm 3 tầng rõ ràng:

```text
┌─────────────────────────────────────────────────────────┐
│  Tầng 3: Orchestration & Agents (src/agents/)           │
│  - AgentOrchestrator: dispatch, pipeline, route_and_run │
│  - RouterAgent, DataProcessorAgent, AnalyzerAgent,      │
│    ReasonerAgent                                        │
├─────────────────────────────────────────────────────────┤
│  Tầng 2: Model Routing (src/agents/model.rs)            │
│  - ModelRole (Router, DataProcessor, Analyzer, Reasoner)│
│  - ModelRegistry: ánh xạ vai trò -> AiProvider          │
├─────────────────────────────────────────────────────────┤
│  Tầng 1: AI Providers (src/mining/ai_provider.rs)       │
│  - Trait AiProvider                                     │
│  - OllamaProvider (local), HuggingFaceProvider (cloud)  │
│  - OpenAI-compatible / Custom providers (mở rộng)       │
└─────────────────────────────────────────────────────────┘
```

**Nguyên lý cốt lõi (học từ `freebuff-main`)**:
- **Tách biệt Provider khỏi Agent**: Agent không biết mình đang gọi Ollama, HuggingFace hay OpenAI; nó chỉ gọi qua `ModelRegistry` theo `ModelRole`.
- **Đúng model cho đúng việc**: Tác vụ phân loại/điều hướng (`Router`) dùng model nhẹ, nhanh; tác vụ suy luận sâu (`Reasoner`) dùng model mạnh.
- **Giao tiếp bằng JSON có cấu trúc**: Mọi `AgentInput` và `AgentOutput` đều chuẩn hóa qua `serde_json::Value` để các agent có thể nối chuỗi (pipeline) với nhau.

---

## 2. Cơ bản: Cách tích hợp & sử dụng Model AI (`AiProvider`)

Mọi model AI trong Realish đều implement trait `AiProvider` tại `src/mining/ai_provider.rs`:

```rust
#[async_trait]
pub trait AiProvider: Send + Sync {
    async fn generate(&self, prompt: &str) -> Result<String, String>;
    fn name(&self) -> &'static str;
}
```

### Các Provider có sẵn
1. **`OllamaProvider`**: Chạy model local qua Ollama HTTP API (`/api/generate`), phù hợp cho dev/offline, không tốn phí API.
   ```rust
   let ollama = Arc::new(OllamaProvider::new("http://localhost:11434", "qwen2.5:7b"));
   ```
2. **`HuggingFaceProvider`**: Gọi HuggingFace Inference API với `model` và optional `token`.
   ```rust
   let hf = Arc::new(HuggingFaceProvider::new("mistralai/Mistral-7B-Instruct-v0.2", token));
   ```

### Gọi trực tiếp một model
```rust
let reply = ollama.generate("Tóm tắt chủ đề: Rust async").await?;
```

---

## 3. Trung cấp: Phân vai Model & Điều hướng (`ModelRole` & `ModelRegistry`)

Khi ứng dụng lớn lên, dùng 1 model cho mọi tác vụ sẽ gặp vấn đề:
- Model lớn thì **chậm và đắt** cho các việc đơn giản như phân loại intent.
- Model nhỏ thì **yếu** khi cần suy luận đa bước.

`src/agents/model.rs` giải quyết bằng `ModelRole`:
- `ModelRole::Router`: Phân loại yêu cầu, chọn agent/pipeline.
- `ModelRole::DataProcessor`: Làm sạch, chuẩn hóa, trích xuất JSON từ dữ liệu thô.
- `ModelRole::Analyzer`: Phân tích xu hướng, chấm điểm chất lượng, tìm điểm nghẽn.
- `ModelRole::Reasoner`: Suy luận chuỗi (Chain-of-Thought), đưa ra quyết định/kế hoạch.

### Cấu hình `ModelRegistry`
```rust
use std::sync::Arc;
use realish::agents::model::{ModelRegistry, ModelRole};
use realish::mining::ai_provider::OllamaProvider;

let fast_model = Arc::new(OllamaProvider::new("http://localhost:11434", "llama3.2:3b"));
let smart_model = Arc::new(OllamaProvider::new("http://localhost:11434", "qwen2.5:14b"));

let registry = Arc::new(
    ModelRegistry::new(smart_model.clone()) // mặc định fallback
        .with_role(ModelRole::Router, fast_model.clone())
        .with_role(ModelRole::DataProcessor, fast_model)
        .with_role(ModelRole::Analyzer, smart_model.clone())
        .with_role(ModelRole::Reasoner, smart_model),
);
```

---

## 4. Chuyên sâu: Kiến trúc Multi-Agent & Luồng chạy (`AgentOrchestrator`)

### Cấu trúc một Agent (`src/agents/mod.rs`)
Mỗi agent gồm:
- `AgentDef`: `id`, `display_name`, `model_role`, `system_prompt`.
- `AgentInput`: `task: String` + `data: serde_json::Value`.
- `AgentOutput`: `agent_id`, `summary`, `data`, `reasoning: Option<String>`, `next_route: Option<String>`.

### 4 Agent tích hợp sẵn (`src/agents/builtin.rs`)
| Agent ID | Vai trò | Nhiệm vụ chính |
|---|---|---|
| `router` | `ModelRole::Router` | Đọc `task` + `data`, trả về `next_route` (`data_processor`, `analyzer`, `reasoner`, hoặc `pipeline`). |
| `data_processor` | `ModelRole::DataProcessor` | Làm sạch, loại trùng, chuẩn hóa dữ liệu thô thành JSON sạch. |
| `analyzer` | `ModelRole::Analyzer` | Tìm pattern, đánh giá chất lượng, chấm điểm, phát hiện bất thường. |
| `reasoner` | `ModelRole::Reasoner` | Suy luận đa bước dựa trên kết quả phân tích, đề xuất quyết định tối ưu. |

### 3 chế độ điều phối của `AgentOrchestrator` (`src/agents/orchestrator.rs`)
1. **Gọi trực tiếp (`dispatch`)**:
   ```rust
   let out = orchestrator.dispatch("analyzer", AgentInput::new("Chấm điểm script", data)).await?;
   ```
2. **Chạy chuỗi cố định (`run_pipeline`)**:
   Output `data` của bước trước tự động làm input `data` cho bước sau:
   ```rust
   let outputs = orchestrator
       .run_pipeline(&["data_processor", "analyzer", "reasoner"], "Xử lý topic mới", raw_data)
       .await?;
   ```
3. **Tự động điều hướng (`route_and_run`)**:
   `RouterAgent` tự quyết định chạy 1 agent chuyên biệt hay chạy cả pipeline:
   ```rust
   let outputs = orchestrator.route_and_run("Phân tích hiệu suất video tuần này", metrics_json).await?;
   ```

---

## 5. Luồng sử dụng thực tế (End-to-End Flow)

Ví dụ luồng xử lý một **Video Job** hoặc **Topic Mining** trong Realish:

```text
[User / UI / Worker]
        │
        ▼  (task + raw_data)
┌───────────────────┐
│   RouterAgent     │  ──► Quyết định: "pipeline"
└───────────────────┘
        │
        ▼
┌───────────────────┐
│DataProcessorAgent │  ──► Chuẩn hóa topics, loại bỏ trùng lặp, xuất JSON sạch
└───────────────────┘
        │ (clean_data)
        ▼
┌───────────────────┐
│   AnalyzerAgent   │  ──► Chấm điểm độ hấp dẫn, độ dài, từ khóa
└───────────────────┘
        │ (analysis + scores)
        ▼
┌───────────────────┐
│   ReasonerAgent   │  ──► Suy luận chọn topic tốt nhất & đề xuất hook mở đầu
└───────────────────┘
        │
        ▼
[Kết quả cuối cùng -> Lưu DB / Hiển thị UI]
```

---

## 6. Hướng dẫn mở rộng tính năng AI

### 6.1. Thêm một Provider mới (ví dụ: OpenAI / Gemini / DeepSeek)
1. Tạo struct mới trong `src/mining/ai_provider.rs` (hoặc `src/agents/providers/`).
2. Implement `#[async_trait] impl AiProvider for MyNewProvider`.
3. Truyền vào `ModelRegistry::with_role(...)`. Không cần sửa code của bất kỳ Agent nào.

### 6.2. Tạo một Agent chuyên biệt mới (ví dụ: `ScriptWriterAgent`)
1. Tạo struct `ScriptWriterAgent` implement trait `Agent` trong `src/agents/builtin.rs` (hoặc file riêng).
2. Định nghĩa `AgentDef` với `id: "script_writer"`, `model_role: ModelRole::Reasoner`, và `system_prompt` chuyên biệt.
3. Đăng ký với orchestrator:
   ```rust
   orchestrator.register(Arc::new(ScriptWriterAgent::new()));
   ```
4. Có thể gọi qua `orchestrator.dispatch("script_writer", ...)` hoặc đưa vào `run_pipeline(&["data_processor", "analyzer", "script_writer"], ...)`.

### 6.3. Thêm Tool Calling / Programmatic Step (Nâng cao)
Giống `freebuff-main` (`run-programmatic-step.ts`):
- Nếu agent cần truy vấn SQLite (`src/db/`), đọc file media (`src/media/`), hoặc gọi FFmpeg:
  - Cho agent trả về JSON chứa trường `"tool_calls": [{"name": "query_db", "args": {...}}]`.
  - Ở tầng `AgentOrchestrator`, đọc `tool_calls`, thực thi hàm Rust tương ứng, rồi gọi lại agent với kết quả tool cho đến khi agent trả về kết quả cuối cùng.

---

## 7. Best Practices & Tối ưu hiệu năng

1. **Luôn ép output JSON**: Trong prompt luôn yêu cầu model trả về JSON hợp lệ; dùng `extract_json` để fallback an toàn khi model bọc trong ```` ```json ... ``` ````.
2. **Tách `Router` dùng model nhỏ**: Giảm độ trễ điều hướng xuống dưới 1 giây khi chạy local với Ollama.
3. **Không block UI thread**: Mọi lời gọi `orchestrator.route_and_run(...)` đều là `async`, hãy chạy qua `tokio::spawn` hoặc `iced::Task::perform` để UI mượt mà.
4. **Test bằng `MockProvider`**: Như trong `src/agents/orchestrator.rs`, luôn viết unit test với `MockProvider` để kiểm tra logic điều hướng và pipeline mà không cần gọi LLM thật.
