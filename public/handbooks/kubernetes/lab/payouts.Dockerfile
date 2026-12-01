# payouts.Dockerfile · the image for Chapter 7: the pretend bank and the payouts job, in one image
FROM python:3.12-slim
RUN useradd --system --uid 10001 --no-create-home payouts
COPY bank.py payouts.py /app/
USER 10001
CMD ["python3", "/app/payouts.py"]
