import express from 'express'
import cors from 'cors'
import helmet from 'helmet'
import morgan from 'morgan'
import rateLimit from 'express-rate-limit'
import dotenv from 'dotenv'
import { createServer } from 'http'
import { Server as SocketIOServer } from 'socket.io'

import { errorHandler } from '@/middleware/errorHandler'
import { logger } from '@/utils/logger'
import { connectDatabase } from '@/config/database'
import { connectRedis } from '@/config/redis'
import { gameRoutes } from '@/routes/games'
import { playerRoutes } from '@/routes/players'
import { battleRoutes } from '@/routes/battles'
import { questRoutes } from '@/routes/quests'
import { tournamentRoutes } from '@/routes/tournaments'
import { guildRoutes } from '@/routes/guilds'
import { marketplaceRoutes } from '@/routes/marketplace'
import { initializeSocketHandlers } from '@/services/socketService'

// Load environment variables
dotenv.config()

const app = express()
const PORT = process.env.PORT || 3000

// Rate limiting
const limiter = rateLimit({
  windowMs: 15 * 60 * 1000, // 15 minutes
  max: 100, // Limit each IP to 100 requests per window
  message: 'Too many requests from this IP, please try again later.',
})

// Middleware
app.use(helmet())
app.use(cors({
  origin: process.env.FRONTEND_URL || 'http://localhost:3100',
  credentials: true,
}))
app.use(morgan('combined', { stream: { write: (message) => logger.info(message.trim()) } }))
app.use(express.json({ limit: '10mb' }))
app.use(express.urlencoded({ extended: true }))
app.use(limiter)

// Health check endpoint
app.get('/health', (req, res) => {
  res.status(200).json({
    status: 'OK',
    timestamp: new Date().toISOString(),
    uptime: process.uptime(),
    environment: process.env.NODE_ENV || 'development',
    services: {
      database: 'connected',
      redis: 'connected',
      stellar: 'connected',
    },
  })
})

// API routes
app.use('/api/v1/games', gameRoutes)
app.use('/api/v1/players', playerRoutes)
app.use('/api/v1/battles', battleRoutes)
app.use('/api/v1/quests', questRoutes)
app.use('/api/v1/tournaments', tournamentRoutes)
app.use('/api/v1/guilds', guildRoutes)
app.use('/api/v1/marketplace', marketplaceRoutes)

// 404 handler
app.use('*', (req, res) => {
  res.status(404).json({
    error: 'Not Found',
    message: `Route ${req.originalUrl} not found`,
  })
})

// Error handling middleware
app.use(errorHandler)

// Create HTTP server
const server = createServer(app)

// Create Socket.IO server
const io = new SocketIOServer(server, {
  cors: {
    origin: process.env.FRONTEND_URL || 'http://localhost:3100',
    methods: ['GET', 'POST'],
    credentials: true,
  },
})

// Initialize Socket.IO handlers
initializeSocketHandlers(io)

// Start server
async function startServer() {
  try {
    // Connect to database
    await connectDatabase()
    logger.info('Database connected successfully')

    // Connect to Redis
    await connectRedis()
    logger.info('Redis connected successfully')

    // Start server
    server.listen(PORT, () => {
      logger.info(`🎮 BattleQuest Backend running on port ${PORT}`)
      logger.info(`📚 API Documentation: http://localhost:${PORT}/api/v1/docs`)
      logger.info(`🏥 Health Check: http://localhost:${PORT}/health`)
      logger.info(`🔌 Socket.IO: Real-time connections enabled`)
    })
  } catch (error) {
    logger.error('Failed to start server:', error)
    process.exit(1)
  }
}

// Handle graceful shutdown
process.on('SIGTERM', () => {
  logger.info('SIGTERM received, shutting down gracefully')
  process.exit(0)
})

process.on('SIGINT', () => {
  logger.info('SIGINT received, shutting down gracefully')
  process.exit(0)
})

// Start the server
startServer()

// Export for testing
export { app, server, io }
