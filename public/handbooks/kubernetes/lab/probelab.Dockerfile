# probelab.Dockerfile · the image for Chapters 4 and 5 (no dependencies: only the slim base and one file)
FROM python:3.12-slim
RUN useradd --system --uid 10001 --no-create-home probelab
COPY probelab.py /app/
USER 10001
CMD ["python3", "/app/probelab.py"]
